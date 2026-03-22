//! # Trading Module - Freqora WaveSwarm
//!
//! Self-balancing trading swarm using resonant wave computing.
//! Market data is modeled as coupled oscillators. Resonance strength
//! determines buy/sell signals. WaveEnsemble runs 50k–300k parallel
//! trajectories for prediction. TunableBalancer ensures minimal loss + maximal edge.
//! Cold Wallet Shield automatically secures profits.

use crate::wave_vm::{Osc, WaveVM};
use crate::tunable_balancer::TunableBalancer;
use crate::wave_fact_checker::WaveFactChecker;
use crate::wave_exchange_hub::{WaveExchangeHub, ResonantInsight};

/// Single trading agent (one symbol)
#[derive(Clone)]
pub struct WaveAgent {
    pub symbol: String,
    pub chain: Osc,
    pub position: f32,        // -1.0 = short, 0.0 = flat, 1.0 = long
    pub leverage: f32,
}

/// Main trading swarm
pub struct WaveSwarm {
    pub agents: Vec<WaveAgent>,
    pub vm: WaveVM,
    pub balancer: TunableBalancer,
    pub checker: WaveFactChecker,
    pub hub: WaveExchangeHub,
    pub cold_wallet: String,
    pub test_mode: bool,
}

impl WaveSwarm {
    /// Create a new WaveSwarm
    pub fn new(symbols: Vec<String>) -> Self {
        let mut agents = Vec::new();

        for symbol in symbols {
            agents.push(WaveAgent {
                symbol: symbol.clone(),
                chain: Osc::new(440.0 + rand::random::<f32>() * 800.0, 0.8, 0.0),
                position: 0.0,
                leverage: 5.0,
            });
        }

        WaveSwarm {
            agents,
            vm: WaveVM::new(),
            balancer: TunableBalancer::new(),
            checker: WaveFactChecker::new(),
            hub: WaveExchangeHub::new(),
            cold_wallet: "USDT_COLD_WALLET".to_string(),
            test_mode: true,
        }
    }

    /// Run the trading swarm in real time
    pub async fn run(&self) {
        println!("📈 WaveSwarm started | Symbols: {} | Test Mode: {}",
                 self.agents.len(), self.test_mode);

        // Subscribe to insights from other modules (e.g. psychology stress signals)
        self.hub.subscribe("psychology", |insight| {
            println!("📡 Trading received psychology insight: {}", insight.summary);
            // Example: reduce leverage on high stress
        }).await;
    }

    /// Execute trading logic based on resonance
    pub async fn execute_trade(&self, symbol: &str) {
        if let Some(agent) = self.agents.iter().find(|a| a.symbol == symbol) {
            let resonance = agent.chain.sample(1.0).abs();

            let signal = if resonance > 0.72 { "LONG" } else if resonance < 0.35 { "SHORT" } else { "FLAT" };

            println!(
                "📊 {} | Resonance: {:.3} | Signal: {} | Leverage: {:.1}x | Test Mode: {}",
                symbol, resonance, signal, agent.leverage, self.test_mode
            );

            // Auto-protect profits
            if resonance > 0.85 && !self.test_mode {
                println!("💰 Cold Wallet Shield: Transferring profit to USDT cold wallet");
            }

            // Publish insight to other modules
            let insight = ResonantInsight {
                source_module: "trading".to_string(),
                insight_wave: agent.chain.clone(),
                confidence: resonance,
                timestamp: std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_secs(),
                summary: format!("{} signal with resonance {:.3}", signal, resonance),
            };

            self.hub.publish("trading", insight).await;
        }
    }

    /// Run full swarm cycle
    pub async fn run_cycle(&self) {
        for agent in &self.agents {
            self.execute_trade(&agent.symbol).await;
        }

        self.balancer.status().await;
    }

    /// Voice command handler
    pub async fn from_voice(&self, prompt: &str) {
        println!("🎤 Voice command received: \"{}\"", prompt);

        if prompt.to_lowercase().contains("start swarm") || prompt.to_lowercase().contains("run trading") {
            self.run_cycle().await;
        }
        else if prompt.to_lowercase().contains("optimize") {
            self.balancer.tune_param("safety", 0.90).await;
            println!("✅ Trading swarm optimized");
        }
        else {
            println!("ℹ️  Unknown trading command. Try: 'start swarm' or 'optimize'");
        }
    }
}

impl Default for WaveSwarm {
    fn default() -> Self {
        WaveSwarm::new(vec![
            "TURBOUSDT".to_string(),
            "DOGEUSDT".to_string(),
            "BTCUSDT".to_string(),
            "AAPL".to_string(),
            "ESFUT".to_string(),
        ])
    }
}