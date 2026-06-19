/// Audio Activity Detection — 检测所有类型的声音（人声、环境声、音乐等）
/// 
/// 纯信号处理，无模型依赖，适用于 CLAP 前置过滤
/// 
/// # 设计原则
/// - 高召回：宁可多送一些给 CLAP，也别漏掉有效内容
/// - 低延迟：< 1ms / 秒音频
/// - 自适应：根据音频底噪动态调整阈值

mod detector;
mod config;
mod segment;

pub use detector::AudioActivityDetector;
pub use config::DetectorConfig;
pub use segment::AudioSegment;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_silence_detection() {
        let config = DetectorConfig::default();
        let detector = AudioActivityDetector::new(config);
        
        // 生成 2 秒静音
        let silence = vec![0.0f32; 32000];
        let segments = detector.detect(&silence, 16000);
        
        assert!(segments.is_empty(), "静音应该没有有声段");
    }

    #[test]
    fn test_tone_detection() {
        let config = DetectorConfig::default();
        let detector = AudioActivityDetector::new(config);
        
        // 生成 3 秒正弦波（中间 1 秒有声）
        let sr: u32 = 16000;
        let mut audio = vec![0.0f32; (sr * 3) as usize];
        
        // 中间 1 秒放 440Hz 正弦波
        for i in sr..sr * 2 {
            audio[i as usize] = (2.0 * std::f32::consts::PI * 440.0 * i as f32 / sr as f32).sin() * 0.5;
        }
        
        let segments = detector.detect(&audio, sr);
        
        assert!(!segments.is_empty(), "正弦波应该检测到有声段");
        assert!(segments[0].duration_ms_at(sr) > 100.0, "有声段应该足够长");
    }

    #[test]
    fn test_mixed_audio() {
        let config = DetectorConfig::default();
        let detector = AudioActivityDetector::new(config);
        
        let sr: u32 = 16000;
        let mut audio = vec![0.0f32; (sr * 3) as usize]; // 3 秒
        
        // 中间 1 秒放声音
        for i in sr..sr * 2 {
            audio[i as usize] =
                (2.0 * std::f32::consts::PI * 440.0 * i as f32 / sr as f32).sin() * 0.3;
        }
        
        let segments = detector.detect(&audio, sr);
        
        assert_eq!(segments.len(), 1, "应该只有一个有声段");
        assert!(
            segments[0].start_sample < (sr * 2) as usize,
            "有声段应该在中间"
        );
        assert!(segments[0].end_sample > sr as usize, "有声段应该在中间");
    }
}
