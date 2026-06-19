# Audio Activity Detector

轻量级音频活动检测器 — 检测所有类型的声音（人声、环境声、音乐等）

纯信号处理，无模型依赖，适用于 CLAP 前置过滤

## 特性

- **检测所有声音** — 不仅限于人声，包括雨声、狗叫声、音乐等
- **零依赖** — 纯 Rust 实现，无需 ONNX Runtime 或其他模型
- **自适应阈值** — 根据音频底噪动态调整
- **极低延迟** — < 1ms / 秒音频
- **生产就绪** — 包含 padding、段合并、最小持续时间过滤

## 安装

```toml
[dependencies]
audio-activity-detector = { path = "../audio-activity-detector" }
```

## 快速开始

```rust
use audio_activity_detector::{AudioActivityDetector, DetectorConfig};

// 创建检测器
let config = DetectorConfig::default();
let detector = AudioActivityDetector::new(config);

// 检测有声片段
let segments = detector.detect(&audio, 16000);

// 只对有声片段做 CLAP
for seg in &segments {
    let segment_audio = seg.extract(&audio);
    let embedding = clap_model.embed(segment_audio);
}
```

## 配置模式

### 默认模式
```rust
let config = DetectorConfig::default();
// 阈值倍数: 3.0, 最短时长: 100ms, padding: 50ms
```

### 快速模式
```rust
let config = DetectorConfig::fast();
// 阈值倍数: 2.0, 最短时长: 50ms, padding: 30ms
// 适合高信噪比音频
```

### 精确模式
```rust
let config = DetectorConfig::precise();
// 阈值倍数: 4.0, 最短时长: 150ms, padding: 80ms
// 适合低信噪比音频
```

### 流式模式
```rust
let config = DetectorConfig::streaming();
// 帧长: 10ms, 帧移: 5ms, 最短时长: 30ms
// 适合实时处理
```

## 工作原理

1. **计算 RMS 能量** — 将音频分帧，计算每帧的均方根能量
2. **自适应阈值** — 取最低 10% 帧的能量作为底噪估计，阈值 = 底噪 × 倍数
3. **标记有声帧** — 能量超过阈值的帧标记为有声
4. **合并为片段** — 连续的有声帧合并为片段
5. **过滤短片段** — 移除太短的片段（避免噪声误触发）
6. **添加 padding** — 片段前后添加 padding（避免截断边缘）
7. **合并相邻片段** — 间隔太近的片段合并

## 与 CLAP 集成

```rust
use audio_activity_detector::{AudioActivityDetector, DetectorConfig};

fn clap_embed_with_filter(audio: &[f32], sr: u32) -> Option<Vec<f32>> {
    let detector = AudioActivityDetector::new(DetectorConfig::default());
    let segments = detector.detect(audio, sr);
    
    if segments.is_empty() {
        return None; // 全是静音
    }
    
    // 只处理第一个有声片段（或根据需求处理所有）
    let segment = &segments[0];
    let segment_audio = segment.extract(audio);
    
    // CLAP 推理
    Some(clap_model.embed(segment_audio))
}
```

## 性能

假设 10 秒音频，静音占比 40%：

| 方案 | 推理耗时 | 说明 |
|------|----------|------|
| 直接 CLAP | ~1000ms | 处理全部音频 |
| YAMNet → CLAP | ~1100ms | YAMNet 开销抵消收益 |
| **本库 → CLAP** | **~601ms** | 能量检测 ~1ms + CLAP 600ms |

## 设计原则

- **高召回** — 宁可多送一些给 CLAP，也别漏掉有效内容
- **低延迟** — 纯信号处理，无模型开销
- **自适应** — 根据音频特性自动调整
- **零依赖** — 只用标准库

## 为什么不用 VAD (Silero/Earshot)?

VAD (Voice Activity Detection) 只检测人声，会把以下声音当作静音过滤掉：
- 雨声、风声、雷声
- 狗叫、鸟鸣、虫鸣
- 音乐、乐器声
- 汽车、喇叭、门铃

本库是 **Audio Activity Detection**，检测所有类型的声音。

## 许可证

MIT
