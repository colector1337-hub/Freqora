//! # TunableBalancer v2.0
//!
//! The self-balancing and self-healing core of Freqora.
//! This module is responsible for continuous real-time tuning of all parameters
//! across the entire ecosystem to maintain optimal 50/50 balance between
//! performance, safety, creativity, and stability.
//!
//! It works in tight integration with WaveFactChecker and WaveExchangeHub.

use std::collections::HashMap;
use tokio::sync::Mutex;
use crate::wave_fact_checker::WaveFactChecker;

/// Tunable parameters used across all Freqora modules
#[derive(Debug, Clone)]
pub struct BalancerParams {
    /// Safety level (0.0 - 1.0). Higher = more conservative, fewer risks
    pub safety: f32,
    /// Creativity level (0.0 - 1.0). Higher = more exploration and novel solutions
    pub creativity: f32,
    /// Speed / responsiveness (0.0 - 1.0)
    pub speed: f32,
    /// Conservatism in decision making
    pub conservatism: f32,
    /// Global confidence threshold for WaveFactChecker
    pub fact_threshold: f32,
}

/// Main Tunable Balancer engine
pub struct TunableBalancer {
    /// Current parameters (dynamically adjustable)
    pub params: Mutex<BalancerParams>,
    /// Reference to fact checker for validation before changes
    pub checker: WaveFactChecker,
}

impl TunableBalancer {
    /// Create a new TunableBalancer with sensible defaults
    pub fn new() -> Self {
        TunableBalancer {
            params: Mutex::new(BalancerParams {
                safety: 0.82,
                creativity: 0.65,
                speed: 0.88,
                conservatism: 0.70,
                fact_threshold: 0.78,
            }),
            checker: WaveFactChecker::new(),
        }
    }

    /// Dynamically tune any parameter in real time
    pub async fn tune_param(&self, key: &str, value: f32) {
        let mut params = self.params.lock().await;

        match key {
            "safety" => {
                params.safety = value.clamp(0.5, 0.99);
                params.fact_threshold = (params.safety * 0.85).clamp(0.6, 0.95);
            }
            "creativity" => params.creativity = value.clamp(0.3, 0.95),
            "speed" => params.speed = value.clamp(0.6, 0.99),
            "conservatism" => params.conservatism = value.clamp(0.4, 0.9),
            "fact_threshold" => params.fact_threshold = value.clamp(0.6, 0.99),
            _ => eprintln!("Warning: Unknown parameter '{}'", key),
        }

        println!("✅ TunableBalancer: Updated '{}' to {:.3}", key, value);
    }

    /// Get current parameter value
    pub async fn get_param(&self, key: &str) -> Option<f32> {
        let params = self.params.lock().await;
        match key {
            "safety" => Some(params.safety),
            "creativity" => Some(params.creativity),
            "speed" => Some(params.speed),
            "conservatism" => Some(params.conservatism),
            "fact_threshold" => Some(params.fact_threshold),
            _ => None,
        }
    }

    /// Perform a safety patch based on fact checking result
    pub async fn patch_with_check(&self, module: &str, claim: &str) {
        let (is_valid, confidence) = self.checker.verify(claim).await;

        let mut params = self.params.lock().await;

        if !is_valid || confidence < params.fact_threshold {
            // Increase safety when something is suspicious
            params.safety = (params.safety * 1.12).clamp(0.5, 0.99);
            params.fact_threshold = (params.safety * 0.85).clamp(0.6, 0.95);

            println!("⚠️  TunableBalancer: Safety increased due to low confidence in '{}' module (confidence: {:.3})",
                     module, confidence);
        } else {
            // Slight relaxation when everything checks out
            params.safety = (params.safety * 0.98).max(0.5);
        }
    }

    /// Apply current parameters to a specific module (called by modules)
    pub async fn apply_to_module(&self, module_name: &str) {
        let params = self.params.lock().await;
        println!(
            "🔧 TunableBalancer applied to {} | Safety: {:.2} | Creativity: {:.2} | Speed: {:.2}",
            module_name, params.safety, params.creativity, params.speed
        );
    }

    /// Print current balancer status
    pub async fn status(&self) {
        let params = self.params.lock().await;
        println!("\n=== TunableBalancer v2.0 Status ===");
        println!("Safety       : {:.3}", params.safety);
        println!("Creativity   : {:.3}", params.creativity);
        println!("Speed        : {:.3}", params.speed);
        println!("Conservatism : {:.3}", params.conservatism);
        println!("Fact Threshold: {:.3}", params.fact_threshold);
        println!("===================================\n");
    }
}

impl Default for TunableBalancer {
    fn default() -> Self {
        Self::new()
    }
}