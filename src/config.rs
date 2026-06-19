/// 检测器配置

#[derive(Debug, Clone)]
pub struct DetectorConfig {
    /// 帧长度（毫秒）
    pub frame_ms: f32,
    
    /// 帧移（毫秒）
    pub hop_ms: f32,
    
    /// 能量阈值倍数（相对于底噪）
    /// 例如 3.0 表示阈值 = 底噪 × 3
    pub threshold_multiplier: f32,
    
    /// 最小有声段长度（毫秒）
    /// 低于此值的片段会被过滤（避免噪声误触发）
    pub min_duration_ms: f32,
    
    /// 有声段前后 padding（毫秒）
    /// 避免截断有效内容的边缘
    pub padding_ms: f32,
    
    /// 合并间隔（毫秒）
    /// 间隔小于此值的有声段会被合并
    pub merge_gap_ms: f32,
    
    /// 底噪估计百分位数
    /// 取能量最低的 N% 帧作为底噪估计
    pub noise_percentile: f32,
}

impl Default for DetectorConfig {
    fn default() -> Self {
        Self {
            frame_ms: 20.0,
            hop_ms: 10.0,
            threshold_multiplier: 3.0,
            min_duration_ms: 100.0,
            padding_ms: 50.0,
            merge_gap_ms: 200.0,
            noise_percentile: 10.0,
        }
    }
}

impl DetectorConfig {
    /// 快速模式：更宽松的阈值，适合高信噪比音频
    pub fn fast() -> Self {
        Self {
            threshold_multiplier: 2.0,
            min_duration_ms: 50.0,
            padding_ms: 30.0,
            merge_gap_ms: 100.0,
            ..Default::default()
        }
    }
    
    /// 精确模式：更严格的阈值，适合低信噪比音频
    pub fn precise() -> Self {
        Self {
            threshold_multiplier: 4.0,
            min_duration_ms: 150.0,
            padding_ms: 80.0,
            merge_gap_ms: 300.0,
            ..Default::default()
        }
    }
    
    /// 流式模式：适合实时处理
    pub fn streaming() -> Self {
        Self {
            frame_ms: 10.0,
            hop_ms: 5.0,
            min_duration_ms: 30.0,
            padding_ms: 20.0,
            merge_gap_ms: 50.0,
            ..Default::default()
        }
    }
}
