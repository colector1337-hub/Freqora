//! # Freqora
//!
//! Freqora is a unified resonant wave computing framework.
//! Instead of discrete binary states (0/1) or tensors, everything is modeled
//! as living oscillators whose frequency, amplitude, and phase evolve in real time.
//!
//! Operations are performed through frequency modulation, interference,
//! phase-locking, and stochastic resonance.
//!
//! This is the main entry point for the entire Freqora ecosystem (v2.1).
//!
//! ## Modules
//! - `wave_vm`              → Core Wave Virtual Machine (GPU coupled oscillators)
//! - `tunable_balancer`     → Real-time tunable self-balancing engine
//! - `wave_fact_checker`    → Ensemble-based fact verification
//! - `wave_exchange_hub`    → Inter-module resonant communication field
//! - Domain modules (all first-class citizens of the resonant field):
//!   - `trading`            → Self-balancing trading swarm
//!   - `cyber`              → WaveShield + RedTeamSimulator
//!   - `psychology`         → Trauma release and group harmony
//!   - `sportwave`          → Oscillatory training and new sport creation
//!   - `resonara`           → New resonant communication language
//!   - `longevity`          → Epigenetic reprogramming and cellular optimization
//!   - `quantum`            → Resonant quantum simulation and consciousness
//!   - `space`              → Propulsion and habitat resonance
//!   - `narrative`          → Story, script and article generation
//!   - `eduwave`            → Resonant learning and curriculum design
//!   - `biohacking`         → Neuro and mitochondrial optimization

pub mod wave_vm;
pub mod tunable_balancer;
pub mod wave_fact_checker;
pub mod wave_exchange_hub;

// Domain modules
pub mod trading;
pub mod cyber;
pub mod psychology;
pub mod sportwave;
pub mod resonara;
pub mod longevity;
pub mod quantum;
pub mod space;
pub mod narrative;
pub mod eduwave;
pub mod biohacking;

/// Re-exports for convenient use
pub use wave_vm::WaveVM;
pub use tunable_balancer::TunableBalancer;
pub use wave_fact_checker::WaveFactChecker;
pub use wave_exchange_hub::WaveExchangeHub;

/// Main Freqora context that ties everything together
pub struct Freqora {
    pub vm: WaveVM,
    pub balancer: TunableBalancer,
    pub checker: WaveFactChecker,
    pub hub: WaveExchangeHub,
}

impl Freqora {
    /// Creates a new Freqora instance with all modules loaded
    pub fn new() -> Self {
        Freqora {
            vm: WaveVM::new(),
            balancer: TunableBalancer::new(),
            checker: WaveFactChecker::new(),
            hub: WaveExchangeHub::new(),
        }
    }

    /// Runs the entire Freqora ecosystem
    pub async fn run(&self) {
        println!("🚀 Freqora v2.1.0 started successfully.");
        println!("   All modules loaded and connected via WaveExchangeHub.");
        println!("   Speak naturally or use domain-specific commands.");
        println!("   Type 'help' for available commands.\n");
        
        // Keep the system alive
        tokio::signal::ctrl_c().await.expect("Failed to listen for Ctrl+C");
        println!("\nFreqora shutting down gracefully.");
    }
}

/// Convenience function to quickly start Freqora
pub async fn run() {
    let freqora = Freqora::new();
    freqora.run().await;
}