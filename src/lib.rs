pub mod modulation;
pub mod output;

pub use modulation::{
    modulate_ask, modulate_ask_bytes, modulate_ook, modulate_ook_bytes, AskConfig, AskMode,
};
pub use output::{write_iq_raw_f32, write_iq_wav};

#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

#[cfg(feature = "wasm")]
#[wasm_bindgen]
pub fn modulate_ook_wasm(
    bits: &[u8],
    baud_rate: f32,
    sample_rate: u32,
    high_level: f32,
    low_level: f32,
) -> Vec<f32> {
    let config = AskConfig {
        baud_rate,
        sample_rate,
        high_level,
        low_level,
        mode: AskMode::Ook,
        carrier_freq_hz: 0.0,
    };
    let iq = modulate_ook(bits, &config);
    let mut out = Vec::with_capacity(iq.len() * 2);
    for (i, q) in iq {
        out.push(i);
        out.push(q);
    }
    out
}
