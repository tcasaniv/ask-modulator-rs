use std::f32::consts::PI;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AskMode {
    /// On-Off Keying (Bit 1 = High, Bit 0 = 0.0)
    Ook,
    /// 2-ASK con nivel bajo configurable (ej. 0.2 o índice m)
    Ask2,
    /// 4-ASK multinivel (2 bits por símbolo: 00, 01, 10, 11)
    Ask4,
}

#[derive(Debug, Clone)]
pub struct AskConfig {
    pub baud_rate: f32,
    pub sample_rate: u32,
    pub high_level: f32,
    pub low_level: f32,
    pub mode: AskMode,
    pub carrier_freq_hz: f32, // Desplazamiento IF en Hz (0.0 = banda base pura)
}

impl Default for AskConfig {
    fn default() -> Self {
        Self {
            baud_rate: 1000.0,
            sample_rate: 48000,
            high_level: 1.0,
            low_level: 0.0,
            mode: AskMode::Ook,
            carrier_freq_hz: 0.0,
        }
    }
}

pub fn modulate_ook(bits: &[u8], config: &AskConfig) -> Vec<(f32, f32)> {
    let samples_per_symbol = ((config.sample_rate as f32) / config.baud_rate).round().max(1.0) as usize;
    let total_samples = bits.len() * samples_per_symbol;
    let mut iq = Vec::with_capacity(total_samples);
    let phase_inc = 2.0 * PI * config.carrier_freq_hz / (config.sample_rate as f32);

    let mut sample_idx = 0usize;
    for &b in bits {
        let amp = if b != 0 { config.high_level } else { config.low_level };
        for _ in 0..samples_per_symbol {
            if config.carrier_freq_hz.abs() > 1e-4 {
                let phase = (sample_idx as f32) * phase_inc;
                iq.push((amp * phase.cos(), amp * phase.sin()));
            } else {
                iq.push((amp, 0.0));
            }
            sample_idx += 1;
        }
    }
    iq
}

pub fn modulate_ook_bytes(bytes: &[u8], config: &AskConfig) -> Vec<(f32, f32)> {
    let mut bits = Vec::with_capacity(bytes.len() * 8);
    for &byte in bytes {
        for bit_idx in (0..8).rev() {
            bits.push((byte >> bit_idx) & 1);
        }
    }
    modulate_ook(&bits, config)
}

pub fn modulate_ask(bits: &[u8], config: &AskConfig) -> Vec<(f32, f32)> {
    match config.mode {
        AskMode::Ook | AskMode::Ask2 => modulate_ook(bits, config),
        AskMode::Ask4 => {
            let samples_per_symbol = ((config.sample_rate as f32) / config.baud_rate).round().max(1.0) as usize;
            let num_symbols = (bits.len() + 1) / 2;
            let mut iq = Vec::with_capacity(num_symbols * samples_per_symbol);
            let phase_inc = 2.0 * PI * config.carrier_freq_hz / (config.sample_rate as f32);

            let mut sample_idx = 0usize;
            for chunk in bits.chunks(2) {
                let dibit = if chunk.len() == 2 {
                    (chunk[0] << 1) | chunk[1]
                } else {
                    chunk[0] << 1
                };

                // Niveles normalizados de 4-ASK: 00 -> 0.25, 01 -> 0.5, 10 -> 0.75, 11 -> 1.0
                let amp = match dibit {
                    0b00 => config.low_level,
                    0b01 => config.low_level + (config.high_level - config.low_level) * 0.333,
                    0b10 => config.low_level + (config.high_level - config.low_level) * 0.666,
                    _ => config.high_level,
                };

                for _ in 0..samples_per_symbol {
                    if config.carrier_freq_hz.abs() > 1e-4 {
                        let phase = (sample_idx as f32) * phase_inc;
                        iq.push((amp * phase.cos(), amp * phase.sin()));
                    } else {
                        iq.push((amp, 0.0));
                    }
                    sample_idx += 1;
                }
            }
            iq
        }
    }
}

pub fn modulate_ask_bytes(bytes: &[u8], config: &AskConfig) -> Vec<(f32, f32)> {
    let mut bits = Vec::with_capacity(bytes.len() * 8);
    for &byte in bytes {
        for bit_idx in (0..8).rev() {
            bits.push((byte >> bit_idx) & 1);
        }
    }
    modulate_ask(&bits, config)
}
