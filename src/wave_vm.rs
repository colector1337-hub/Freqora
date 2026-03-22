//! # WaveVM - Freqora Wave Virtual Machine
//!
//! The core engine of Freqora.
//! Everything in Freqora is built on top of coupled oscillators.
//! This module provides the Wave Virtual Machine that simulates,
//! evolves, and computes using living waveforms in real time.
//!
//! Frequency, amplitude, and phase are the fundamental primitives.
//! All operations (FM, AM, interference, resonance, logic) are native.

use std::sync::Arc;
use tokio::sync::Mutex;

/// Basic Oscillator - the fundamental unit of computation in Freqora
#[derive(Clone, Debug)]
pub struct Osc {
    /// Instantaneous frequency (Hz) - represents value/state
    pub freq: f32,
    /// Amplitude (0.0 - 1.0) - represents energy/intensity
    pub amp: f32,
    /// Phase offset (radians) - represents memory/context
    pub phase: f32,
    /// Wave shape type
    pub shape: WaveShape,
}

/// Supported wave shapes
#[derive(Clone, Debug, PartialEq)]
pub enum WaveShape {
    Sine,
    Saw,
    Square,
    Triangle,
    Custom,
}

/// Wave Virtual Machine - manages thousands of coupled oscillators
pub struct WaveVM {
    /// All active oscillators in the system
    pub oscillators: Vec<Osc>,
    /// Global time counter (for continuous evolution)
    pub time: f32,
    /// Coupling strength between oscillators (Kuramoto-like)
    pub coupling: f32,
}

impl Osc {
    /// Create a new oscillator
    pub fn new(freq: f32, amp: f32, phase: f32) -> Self {
        Osc {
            freq,
            amp,
            phase,
            shape: WaveShape::Sine,
        }
    }

    /// Generate waveform sample at time t
    pub fn sample(&self, t: f32) -> f32 {
        match self.shape {
            WaveShape::Sine => self.amp * (2.0 * std::f32::consts::PI * self.freq * t + self.phase).sin(),
            WaveShape::Saw => self.amp * (2.0 * (self.freq * t % 1.0) - 1.0),
            WaveShape::Square => self.amp * (2.0 * (self.freq * t % 1.0).round() - 1.0),
            WaveShape::Triangle => self.amp * (4.0 * ((self.freq * t % 1.0) - 0.5).abs() - 1.0),
            WaveShape::Custom => self.amp * (2.0 * std::f32::consts::PI * self.freq * t + self.phase).sin(),
        }
    }
}

impl WaveVM {
    /// Create a new Wave Virtual Machine
    pub fn new() -> Self {
        WaveVM {
            oscillators: Vec::new(),
            time: 0.0,
            coupling: 0.5,
        }
    }

    /// Add a new oscillator to the system
    pub fn add_oscillator(&mut self, osc: Osc) {
        self.oscillators.push(osc);
    }

    /// Run one simulation step (evolves all oscillators)
    pub fn step(&mut self, dt: f32) {
        self.time += dt;

        // Simple Kuramoto-style coupling between all oscillators
        let n = self.oscillators.len();
        if n == 0 {
            return;
        }

        let mut new_phases = vec![0.0; n];

        for i in 0..n {
            let mut sum = 0.0;
            for j in 0..n {
                if i != j {
                    sum += (self.oscillators[j].phase - self.oscillators[i].phase).sin();
                }
            }
            new_phases[i] = self.oscillators[i].phase
                + dt * (self.oscillators[i].freq + self.coupling * sum / (n as f32));
        }

        // Update phases
        for (i, phase) in new_phases.into_iter().enumerate() {
            self.oscillators[i].phase = phase;
        }
    }

    /// Compute interference between two oscillators (used for logic)
    pub fn interfere(&self, i: usize, j: usize) -> f32 {
        if i >= self.oscillators.len() || j >= self.oscillators.len() {
            return 0.0;
        }
        let a = self.oscillators[i].sample(self.time);
        let b = self.oscillators[j].sample(self.time);
        a * b
    }

    /// Get current system state as summary
    pub fn summary(&self) -> String {
        format!(
            "WaveVM | Oscillators: {} | Time: {:.2}s | Coupling: {:.2}",
            self.oscillators.len(),
            self.time,
            self.coupling
        )
    }
}

impl Default for WaveVM {
    fn default() -> Self {
        Self::new()
    }
}