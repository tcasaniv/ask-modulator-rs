# ask-modulator

[![Crates.io](https://img.shields.io/crates/v/ask-modulator.svg)](https://crates.io/crates/ask-modulator)
[![Documentation](https://docs.rs/ask-modulator/badge.svg)](https://docs.rs/ask-modulator)
[![License: GPL-3.0](https://img.shields.io/badge/License-GPL--3.0-blue.svg)](LICENSE)

High-performance digital Amplitude Shift Keying (ASK) and On-Off Keying (OOK) baseband I/Q modulator in Rust for Software Defined Radio (SDR).

[Leer en Español](README_es.md)

## Features
- **Schemes:** Binary OOK (On-Off Keying), 2-ASK with adjustable low-level, and 4-ASK multilevel.
- **Baseband & IF:** Pure baseband $(I, Q)$ or synthesized IF carrier offset.
- **Inputs:** Raw bit vectors (`&[u8]`) or raw byte streams.
- **Outputs:** Analytic I/Q pairs, WAV I/Q files (16-bit PCM), and raw float32 streams.
- **CLI Tool:** `ask-cli` for modulating text, hex, or bit patterns directly from terminal.
- **WebAssembly Support:** Compatible with `wasm32-unknown-unknown`.

## CLI Usage

```bash
# Modulate hex byte 0xAA (10101010) as OOK at 1200 baud to IQ WAV
ask-cli -m ook -b 1200 --hex AA -o ook_test.wav

# Modulate ASCII text as 4-ASK
ask-cli -m ask4 -b 2400 -d "HELLO SDR" -o ask4_test.wav
```

## License
GPL-3.0-or-later. Part of the [Signals SDR](https://github.com/tcasaniv/signals-sdr) suite.
