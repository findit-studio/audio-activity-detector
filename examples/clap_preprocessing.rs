/// 使用示例：CLAP 前置过滤

use audio_activity_detector::{AudioActivityDetector, DetectorConfig};

fn main() {
    // 示例 1: 基本用法
    basic_usage();
    
    // 示例 2: 不同配置模式
    config_modes();
    
    // 示例 3: 与 CLAP 集成
    clap_integration();
}

fn basic_usage() {
    println!("=== 基本用法 ===");
    
    // 创建检测器
    let config = DetectorConfig::default();
    let detector = AudioActivityDetector::new(config);
    
    // 模拟音频数据（16kHz, 3秒）
    let sr: u32 = 16000;
    let mut audio = vec![0.0f32; (sr * 3) as usize];
    
    // 中间 1 秒放声音
    for i in sr..sr * 2 {
        audio[i as usize] = (2.0 * std::f32::consts::PI * 440.0 * i as f32 / sr as f32).sin() * 0.3;
    }
    
    // 检测有声片段
    let segments = detector.detect(&audio, sr);
    
    println!("检测到 {} 个有声片段:", segments.len());
    for (i, seg) in segments.iter().enumerate() {
        println!(
            "  片段 {}: {:.2}s - {:.2}s (时长: {:.0}ms)",
            i + 1,
            seg.start_sec(sr),
            seg.end_sec(sr),
            seg.duration_ms_at(sr)
        );
    }
}

fn config_modes() {
    println!("\n=== 不同配置模式 ===");
    
    // 快速模式：更宽松，适合高信噪比
    let fast_config = DetectorConfig::fast();
    println!(
        "快速模式: 阈值倍数={}, 最短时长={}ms",
        fast_config.threshold_multiplier, fast_config.min_duration_ms
    );
    
    // 精确模式：更严格，适合低信噪比
    let precise_config = DetectorConfig::precise();
    println!(
        "精确模式: 阈值倍数={}, 最短时长={}ms",
        precise_config.threshold_multiplier, precise_config.min_duration_ms
    );
    
    // 流式模式：适合实时处理
    let stream_config = DetectorConfig::streaming();
    println!(
        "流式模式: 帧长={}ms, 帧移={}ms",
        stream_config.frame_ms, stream_config.hop_ms
    );
}

fn clap_integration() {
    println!("\n=== CLAP 集成示例 ===");
    
    // 假设这是你的 CLAP 处理函数
    fn clap_embed(_audio_segment: &[f32]) -> Vec<f32> {
        // 实际 CLAP 推理
        vec![0.1, 0.2, 0.3] // 示例输出
    }
    
    // 创建检测器
    let config = DetectorConfig::default();
    let detector = AudioActivityDetector::new(config);
    
    // 模拟音频
    let sr: u32 = 16000;
    let audio = vec![0.0f32; (sr * 10) as usize]; // 10秒静音
    
    // 检测有声片段
    let segments = detector.detect(&audio, sr);
    
    if segments.is_empty() {
        println!("全部是静音，跳过 CLAP 处理");
        return;
    }
    
    // 只对有声片段做 CLAP
    let mut embeddings = Vec::new();
    for seg in &segments {
        let segment_audio = seg.extract(&audio);
        let embedding = clap_embed(segment_audio);
        embeddings.push(embedding);
    }
    
    println!(
        "处理了 {} 个有声片段，生成 {} 个嵌入",
        segments.len(),
        embeddings.len()
    );
}
