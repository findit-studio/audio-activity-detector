/// 音频活动检测器 — 核心实现
///
/// 检测所有类型的声音（人声、环境声、音乐等）
/// 纯信号处理，无模型依赖

use crate::config::DetectorConfig;
use crate::segment::AudioSegment;

pub struct AudioActivityDetector {
    config: DetectorConfig,
}

impl AudioActivityDetector {
    pub fn new(config: DetectorConfig) -> Self {
        Self { config }
    }

    /// 检测音频中的有声片段
    ///
    /// # Arguments
    /// * `audio` - f32 音频数据，范围 [-1.0, 1.0]
    /// * `sr` - 采样率（Hz）
    ///
    /// # Returns
    /// 有声片段列表，按时间顺序排列
    pub fn detect(&self, audio: &[f32], sr: u32) -> Vec<AudioSegment> {
        if audio.is_empty() {
            return Vec::new();
        }

        // 1. 计算每帧 RMS 能量
        let rms_values = self.compute_rms(audio, sr);

        // 2. 自适应阈值（基于底噪）
        let threshold = self.compute_adaptive_threshold(&rms_values);

        // 3. 标记有声帧
        let active_frames: Vec<bool> = rms_values.iter().map(|&r| r > threshold).collect();

        // 4. 合并为连续片段
        let raw_segments = self.merge_frames(&active_frames, sr);

        // 5. 过滤太短的片段
        let filtered = self.filter_short_segments(raw_segments);

        // 6. 添加 padding
        let padded = self.add_padding(filtered, audio.len());

        // 7. 合并相邻片段
        let merged = self.merge_adjacent(padded);

        merged
    }

    /// 计算每帧 RMS 能量
    fn compute_rms(&self, audio: &[f32], sr: u32) -> Vec<f32> {
        let frame_size = (sr as f32 * self.config.frame_ms / 1000.0) as usize;
        let hop_size = (sr as f32 * self.config.hop_ms / 1000.0) as usize;

        let mut rms_values = Vec::new();
        let mut pos = 0;

        while pos + frame_size <= audio.len() {
            let frame = &audio[pos..pos + frame_size];
            let rms = compute_frame_rms(frame);
            rms_values.push(rms);
            pos += hop_size;
        }

        rms_values
    }

    /// 自适应阈值计算
    fn compute_adaptive_threshold(&self, rms_values: &[f32]) -> f32 {
        if rms_values.is_empty() {
            return 0.0;
        }

        // 取最低 N% 作为底噪估计
        let mut sorted = rms_values.to_vec();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());

        let idx = (sorted.len() as f32 * self.config.noise_percentile / 100.0) as usize;
        let noise_floor = sorted[idx.min(sorted.len() - 1)];

        // 阈值 = 底噪 × 倍数
        noise_floor * self.config.threshold_multiplier
    }

    /// 合并有声帧为连续片段
    fn merge_frames(&self, active_frames: &[bool], sr: u32) -> Vec<AudioSegment> {
        let hop_samples = (sr as f32 * self.config.hop_ms / 1000.0) as usize;
        let mut segments = Vec::new();
        let mut in_segment = false;
        let mut start = 0;
        let mut rms_sum = 0.0;
        let mut frame_count = 0;

        for (i, &active) in active_frames.iter().enumerate() {
            if active && !in_segment {
                // 进入有声段
                in_segment = true;
                start = i * hop_samples;
                rms_sum = 0.0;
                frame_count = 0;
            }

            if active {
                rms_sum += 1.0; // 简化：用帧数计数
                frame_count += 1;
            }

            if !active && in_segment {
                // 离开有声段
                let end = i * hop_samples;
                let avg_rms = rms_sum / frame_count as f32;
                segments.push(AudioSegment::new(start, end, avg_rms));
                in_segment = false;
            }
        }

        // 处理最后一个片段
        if in_segment {
            let end = active_frames.len() * hop_samples;
            let avg_rms = rms_sum / frame_count as f32;
            segments.push(AudioSegment::new(start, end, avg_rms));
        }

        segments
    }

    /// 过滤太短的片段
    fn filter_short_segments(&self, segments: Vec<AudioSegment>) -> Vec<AudioSegment> {
        let min_samples = (16000.0 * self.config.min_duration_ms / 1000.0) as usize;

        segments
            .into_iter()
            .filter(|s| s.len_samples() >= min_samples)
            .collect()
    }

    /// 添加 padding
    fn add_padding(&self, segments: Vec<AudioSegment>, audio_len: usize) -> Vec<AudioSegment> {
        let padding_samples = (16000.0 * self.config.padding_ms / 1000.0) as usize;

        segments
            .into_iter()
            .map(|s| {
                let start = s.start_sample.saturating_sub(padding_samples);
                let end = (s.end_sample + padding_samples).min(audio_len);
                AudioSegment::new(start, end, s.rms)
            })
            .collect()
    }

    /// 合并相邻片段
    fn merge_adjacent(&self, segments: Vec<AudioSegment>) -> Vec<AudioSegment> {
        if segments.is_empty() {
            return segments;
        }

        let merge_gap_samples = (16000.0 * self.config.merge_gap_ms / 1000.0) as usize;
        let mut merged = Vec::new();
        let mut current = segments[0].clone();

        for seg in segments.into_iter().skip(1) {
            if seg.start_sample - current.end_sample <= merge_gap_samples {
                // 合并
                current.end_sample = seg.end_sample;
                current.rms = (current.rms + seg.rms) / 2.0;
            } else {
                merged.push(current);
                current = seg;
            }
        }
        merged.push(current);

        merged
    }
}

/// 计算单帧 RMS
fn compute_frame_rms(frame: &[f32]) -> f32 {
    if frame.is_empty() {
        return 0.0;
    }
    let sum: f32 = frame.iter().map(|x| x * x).sum();
    (sum / frame.len() as f32).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compute_rms() {
        let frame = vec![0.5, -0.5, 0.5, -0.5];
        let rms = compute_frame_rms(&frame);
        assert!((rms - 0.5).abs() < 1e-6);
    }

    #[test]
    fn test_empty_audio() {
        let detector = AudioActivityDetector::new(DetectorConfig::default());
        let segments = detector.detect(&[], 16000);
        assert!(segments.is_empty());
    }
}
