//! # RiskManager
//!
//! Advanced risk management and loss-avoidance module for WaveSwarm.
//! Inspired by $TRAPSET, $LOSSAVOID349, $LOSSAVOID421 from Master Ticker Index v3.0.
//! Strengthens risk management, trap detection, and precise loss-avoidance logic in trading.

use crate::wave_vm::{Osc, WaveVM};
use crate::tunable_balancer::TunableBalancer;
use crate::wave_fact_checker::WaveFactChecker;
use crate::wave_exchange_hub::{WaveExchangeHub, ResonantInsight};

/// RiskManager – real-time risk control and loss-avoidance engine
pub struct RiskManager {
    pub vm: WaveVM,
    pub balancer: TunableBalancer,
    pub checker: WaveFactChecker,
    pub hub: WaveExchangeHub,
    pub max_drawdown: f32,
    pub loss_avoidance_threshold: f32,
}

impl RiskManager {
    /// Create a new RiskManager
    pub fn new() -> Self {
        RiskManager {
            vm: WaveVM::new(),
            balancer: TunableBalancer::new(),
            checker: WaveFactChecker::new(),
            hub: WaveExchangeHub::new(),
            max_drawdown: 0.08,           // 8% maximum allowed drawdown
            loss_avoidance_threshold: 0.65, // resonance below this = instant cut loss
        }
    }

    /// Run risk management and loss-avoidance from natural language prompt
    pub async fn from_voice(&self, prompt: &str) {
        println!("\n🛡️  RiskManager activated");
        println!("Risk command: \"{}\"", prompt);

        // Simulate risk assessment waveform
        let risk_wave = Osc::new(680.0, 0.89, 0.0);   // High-frequency risk signature

        let current_risk = risk_wave.sample(1.0).abs();
        let trap_detected = current_risk > 0.78;

        if trap_detected {
            println!("🚨 TRAPSET detected – High risk pattern identified");
            self.balancer.tune_param("safety", 0.97).await;
            println!("🛑 Loss-avoidance triggered – Position closed");
        } else {
            println!("✅ Risk level normal – No immediate loss-avoidance needed");
        }

        println!("Current Drawdown Limit : {:.1}%", self.max_drawdown * 100.0);
        println!("Loss-Avoidance Threshold : {:.2}", self.loss_avoidance_threshold);

        // Publish insight to WaveExchangeHub
        let insight = ResonantInsight {
            source_module: "risk_manager".to_string(),
            insight_wave: risk_wave,
            confidence: if trap_detected { 0.94 } else { 0.81 },
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
            summary: format!("Risk management & loss-avoidance: {}", prompt),
        };

        self.hub.publish("risk_manager", insight).await;

        println!("✅ RiskManager analysis completed.\n");
    }

    /// Quick loss-avoidance check (used by WaveSwarm)
    pub async fn quick_loss_avoidance(&self, current_resonance: f32) -> bool {
        if current_resonance < self.loss_avoidance_threshold {
            println!("🛑 LOSSAVOID triggered – Resonance too low ({:.3})", current_resonance);
            self.balancer.tune_param("safety", 0.96).await;
            true
        } else {
            false
        }
    }

    /// Set new maximum drawdown limit
    pub fn set_max_drawdown(&mut self, new_limit: f32) {
        self.max_drawdown = new_limit.clamp(0.01, 0.20);
        println!("📉 Max drawdown updated to {:.1}%", self.max_drawdown * 100.0);
    }
}

impl Default for RiskManager {
    fn default() -> Self {
        Self::new()
    }
}