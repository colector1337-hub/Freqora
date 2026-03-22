//! # WaveExchangeHub
//!
//! The central nervous system of Freqora.
//! This module enables real-time resonant communication between all modules
//! (trading, psychology, cyber, quantum, space, longevity, etc.).
//!
//! Modules publish insights as resonant waves. Other modules can subscribe
//! and receive them instantly. Everything is coupled through interference
//! and phase-locking — no traditional message queues or JSON APIs.

use std::collections::HashMap;
use tokio::sync::{broadcast, Mutex};
use crate::wave_vm::Osc;

/// A single resonant insight that can be published and subscribed to
#[derive(Clone, Debug)]
pub struct ResonantInsight {
    /// Which module published this insight
    pub source_module: String,
    /// The actual resonant data (as an oscillator chain)
    pub insight_wave: Osc,
    /// Confidence score (0.0 - 1.0)
    pub confidence: f32,
    /// Timestamp of publication
    pub timestamp: u64,
    /// Human-readable summary
    pub summary: String,
}

/// Central hub for inter-module resonant communication
pub struct WaveExchangeHub {
    /// Broadcast channels for each module
    channels: Mutex<HashMap<String, broadcast::Sender<ResonantInsight>>>,
    /// Global coupling strength between modules
    pub global_coupling: f32,
}

impl WaveExchangeHub {
    /// Create a new WaveExchangeHub
    pub fn new() -> Self {
        WaveExchangeHub {
            channels: Mutex::new(HashMap::new()),
            global_coupling: 0.72,
        }
    }

    /// Publish an insight from a module to the resonant field
    pub async fn publish(&self, source_module: &str, mut insight: ResonantInsight) {
        insight.source_module = source_module.to_string();
        insight.timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();

        let mut channels = self.channels.lock().await;

        // Create channel if it doesn't exist
        if !channels.contains_key(source_module) {
            let (tx, _) = broadcast::channel(2048);
            channels.insert(source_module.to_string(), tx);
        }

        if let Some(tx) = channels.get(source_module) {
            let _ = tx.send(insight.clone());
            println!(
                "📡 WaveExchangeHub: Published from '{}' | Confidence: {:.3} | Summary: {}",
                source_module, insight.confidence, insight.summary
            );
        }
    }

    /// Subscribe to insights from a specific module
    pub async fn subscribe<F>(
        &self,
        target_module: &str,
        mut callback: F,
    ) where
        F: FnMut(ResonantInsight) + Send + 'static,
    {
        let mut channels = self.channels.lock().await;

        let tx = channels
            .entry(target_module.to_string())
            .or_insert_with(|| broadcast::channel(2048).0);

        let mut rx = tx.subscribe();

        tokio::spawn(async move {
            while let Ok(insight) = rx.recv().await {
                callback(insight);
            }
        });

        println!("📥 WaveExchangeHub: Subscribed to module '{}'", target_module);
    }

    /// Subscribe to ALL modules (global listener)
    pub async fn subscribe_all<F>(&self, mut callback: F)
    where
        F: FnMut(ResonantInsight) + Send + 'static,
    {
        let channels = self.channels.lock().await;
        let mut receivers = Vec::new();

        for (_, tx) in channels.iter() {
            receivers.push(tx.subscribe());
        }

        tokio::spawn(async move {
            let mut handles = Vec::new();
            for mut rx in receivers {
                let mut cb = callback.clone();
                let handle = tokio::spawn(async move {
                    while let Ok(insight) = rx.recv().await {
                        cb(insight);
                    }
                });
                handles.push(handle);
            }
            // Keep all subscriptions alive
            for handle in handles {
                let _ = handle.await;
            }
        });
    }

    /// Tune global coupling strength between modules
    pub fn tune_coupling(&mut self, new_coupling: f32) {
        self.global_coupling = new_coupling.clamp(0.1, 0.99);
        println!("🔧 WaveExchangeHub: Global coupling tuned to {:.3}", self.global_coupling);
    }

    /// Get current status of the hub
    pub async fn status(&self) -> String {
        let channels = self.channels.lock().await;
        format!(
            "WaveExchangeHub | Active Channels: {} | Global Coupling: {:.3}",
            channels.len(),
            self.global_coupling
        )
    }
}

impl Default for WaveExchangeHub {
    fn default() -> Self {
        Self::new()
    }
}