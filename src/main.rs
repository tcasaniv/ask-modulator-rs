use clap::{Parser, ValueEnum};
use ask_modulator::{modulate_ask, modulate_ask_bytes, write_iq_raw_f32, write_iq_wav, AskConfig, AskMode};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, ValueEnum)]
enum CliAskMode {
    Ook,
    Ask2,
    Ask4,
}

#[derive(Parser, Debug)]
#[command(
    name = "ask-cli",
    version = "0.1.0",
    about = "Digital ASK and OOK I/Q baseband modulator for SDR"
)]
struct Args {
    #[arg(short = 'm', long = "mode", value_enum, default_value = "ook")]
    mode: CliAskMode,

    #[arg(short = 'b', long = "baud", default_value_t = 1000.0)]
    baud_rate: f32,

    #[arg(short = 'r', long = "rate", default_value_t = 48000)]
    sample_rate: u32,

    #[arg(long = "if-freq", default_value_t = 0.0)]
    carrier_freq_hz: f32,

    #[arg(short = 'd', long = "data")]
    text_data: Option<String>,

    #[arg(long = "hex")]
    hex_data: Option<String>,

    #[arg(short = 'o', long = "output")]
    output: PathBuf,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    let mode = match args.mode {
        CliAskMode::Ook => AskMode::Ook,
        CliAskMode::Ask2 => AskMode::Ask2,
        CliAskMode::Ask4 => AskMode::Ask4,
    };

    let config = AskConfig {
        baud_rate: args.baud_rate,
        sample_rate: args.sample_rate,
        high_level: 1.0,
        low_level: if matches!(mode, AskMode::Ook) { 0.0 } else { 0.2 },
        mode,
        carrier_freq_hz: args.carrier_freq_hz,
    };

    let iq = if let Some(hex) = args.hex_data {
        let clean = hex.trim_start_matches("0x").replace(" ", "");
        let bytes: Vec<u8> = (0..clean.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&clean[i..i + 2], 16).unwrap_or(0))
            .collect();
        modulate_ask_bytes(&bytes, &config)
    } else if let Some(txt) = args.text_data {
        modulate_ask_bytes(txt.as_bytes(), &config)
    } else {
        // Default 0b10101010
        let bits = vec![1, 0, 1, 0, 1, 0, 1, 0];
        modulate_ask(&bits, &config)
    };

    if args.output.extension().map_or(false, |ext| ext == "wav") {
        write_iq_wav(&args.output, &iq, args.sample_rate)?;
    } else {
        write_iq_raw_f32(&args.output, &iq)?;
    }
    println!("Wrote {} IQ samples to {:?}", iq.len(), args.output);

    Ok(())
}
