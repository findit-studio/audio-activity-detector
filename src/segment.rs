/// 音频片段表示

/// 有声片段
#[derive(Debug, Clone, PartialEq)]
pub struct AudioSegment {
    /// 起始样本索引
    pub start_sample: usize,
    /// 结束样本索引（不包含）
    pub end_sample: usize,
    /// 平均 RMS 能量
    pub rms: f32,
}

impl AudioSegment {
    pub fn new(start_sample: usize, end_sample: usize, rms: f32) -> Self {
        Self {
            start_sample,
            end_sample,
            rms,
        }
    }
    
    /// 片段长度（样本数）
    pub fn len_samples(&self) -> usize {
        self.end_sample - self.start_sample
    }
    
    /// 片段长度（毫秒）
    pub fn duration_ms(&self) -> f32 {
        self.len_samples() as f32 / 16.0 // 假设 16kHz
    }
    
    /// 片段长度（毫秒，指定采样率）
    pub fn duration_ms_at(&self, sr: u32) -> f32 {
        self.len_samples() as f32 / sr as f32 * 1000.0
    }
    
    /// 起始时间（秒）
    pub fn start_sec(&self, sr: u32) -> f32 {
        self.start_sample as f32 / sr as f32
    }
    
    /// 结束时间（秒）
    pub fn end_sec(&self, sr: u32) -> f32 {
        self.end_sample as f32 / sr as f32
    }
    
    /// 提取音频数据
    pub fn extract<'a>(&self, audio: &'a [f32]) -> &'a [f32] {
        &audio[self.start_sample..self.end_sample]
    }
}
