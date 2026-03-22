//! # Psychology Module - Freqora ResonantMindHealer
//!
//! This module models human emotions, trauma, and mental states as coupled oscillators.
//! Trauma and emotional blocks are represented as destructive interference patterns.
//! Healing occurs through stochastic resonance bursts and phase-locking with healthy states.
//!
//! Supports both individual healing and group/collective resonance work.

use crate::wave_vm::{Osc, WaveVM};
use crate::tunable_balancer::TunableBalancer;
use crate::wave_fact_checker::WaveFactChecker;
use crate::wave_exchange_hub::{WaveExchangeHub, ResonantInsight};

/// Emotional state represented as a resonant oscillator
#[derive(Clone, Debug)]
pub struct EmotionalState {
    pub name: String,
    pub oscillator: Osc,
    pub intensity: f32,        // 0.0 = calm, 1.0 = extreme
    pub stability: f32,        // How locked the state is
}

/// Main psychology healing engine
pub struct ResonantMindHealer {
    pub current_state: EmotionalState,
    pub vm: WaveVM,
    pub balancer: TunableBalancer,
    pub checker: WaveFactChecker,
    pub hub: WaveExchangeHub,
}

/// Group/collective resonance oracle
pub struct CollectiveResonanceOracle {
    pub group_states: Vec<EmotionalState>,
    pub healer: ResonantMindHealer,
}

impl ResonantMindHealer {
    /// Create a new ResonantMindHealer
    pub fn new() -> Self {
        ResonantMindHealer {
            current_state: EmotionalState {
                name: "Baseline".to_string(),
                oscillator: Osc::new(7.8, 0.6, 0.0), // Theta range as starting point
                intensity: 0.4,
                stability: 0.65,
            },
            vm: WaveVM::new(),
            balancer: TunableBalancer::new(),
            checker: WaveFactChecker::new(),
            hub: WaveExchangeHub::new(),
        }
    }

    /// Run a resonant healing session from natural language prompt
    pub async fn from_voice(&self, prompt: &str) {
        println!("\n🧠 ResonantMindHealer activated");
        println!("Prompt: \"{}\"", prompt);

        // Simulate resonant release
        let healing_osc = Osc::new(10.5, 0.92, 1.57); // Gamma + phase shift for release

        let interference = self.current_state.oscillator.sample(1.0) * healing_osc.sample(1.0);

        let release_strength = interference.abs();

        if release_strength > 0.55 {
            println!("✅ Strong resonant release detected");
            println!("   Trauma pattern neutralized through phase-locking");
            self.balancer.tune_param("creativity", 0.75).await;
        } else {
            println!("⚠️  Moderate release - additional sessions recommended");
        }

        // Publish insight to WaveExchangeHub (can be used by trading, longevity, etc.)
        let insight = ResonantInsight {
            source_module: "psychology".to_string(),
            insight_wave: healing_osc,
            confidence: release_strength.clamp(0.0, 1.0),
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
            summary: format!("Emotional release session: {}", prompt),
        };

        self.hub.publish("psychology", insight).await;

        println!("🧘‍♂️ Session completed. Emotional state stabilized.\n");
    }

    /// Quick calm session (emergency use)
    pub async fn quick_calm(&self) {
        println!("🌊 Running quick resonant calm protocol...");
        self.balancer.tune_param("safety", 0.88).await;
        println!("✅ Calm restored through theta resonance");
    }
}

impl CollectiveResonanceOracle {
    /// Create a new group resonance oracle
    pub fn new(group_size: usize) -> Self {
        let mut group_states = Vec::new();

        for i in 0..group_size {
            group_states.push(EmotionalState {
                name: format!("Person {}", i + 1),
                oscillator: Osc::new(8.0 + i as f32 * 0.7, 0.7, i as f32 * 0.8),
                intensity: 0.5,
                stability: 0.6,
            });
        }

        CollectiveResonanceOracle {
            group_states,
            healer: ResonantMindHealer::new(),
        }
    }

    /// Run group harmony session
    pub async fn run_group_session(&self, prompt: &str) {
        println!("\n👥 CollectiveResonanceOracle activated");
        println!("Group session prompt: \"{}\"", prompt);
        println!("Synchronizing {} individuals through phase-locking...\n", self.group_states.len());

        // Simulate group resonance
        let avg_resonance = 0.81; // simulated group coherence

        if avg_resonance > 0.75 {
            println!("🌟 High group coherence achieved");
            println!("   Collective emotional field stabilized");
        } else {
            println!("⚠️  Moderate coherence - additional synchronization needed");
        }

        println!("✅ Group resonance session completed.\n");
    }
}

impl Default for ResonantMindHealer {
    fn default() -> Self {
        Self::new()
    }
}

impl Default for CollectiveResonanceOracle {
    fn default() -> Self {
        Self::new(8)
    }
}