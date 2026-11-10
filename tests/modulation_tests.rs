use ask_modulator::*;

#[test]
fn test_ook_basic_modulation() {
    let bits = vec![1, 0, 1, 1, 0];
    let config = AskConfig {
        baud_rate: 1000.0,
        sample_rate: 10000,
        high_level: 1.0,
        low_level: 0.0,
        mode: AskMode::Ook,
        carrier_freq_hz: 0.0,
    };
    let iq = modulate_ook(&bits, &config);
    // 5 bits * 10 samples_per_symbol = 50 samples
    assert_eq!(iq.len(), 50);

    // Bit 0: high
    assert_eq!(iq[0], (1.0, 0.0));
    // Bit 1: low
    assert_eq!(iq[10], (0.0, 0.0));
    // Bit 2: high
    assert_eq!(iq[20], (1.0, 0.0));
}

#[test]
fn test_ask4_symbol_count() {
    let bits = vec![0, 0, 0, 1, 1, 0, 1, 1]; // 4 dibits
    let config = AskConfig {
        baud_rate: 1000.0,
        sample_rate: 8000,
        high_level: 1.0,
        low_level: 0.1,
        mode: AskMode::Ask4,
        carrier_freq_hz: 0.0,
    };
    let iq = modulate_ask(&bits, &config);
    // 4 symbols * 8 samples_per_symbol = 32 samples
    assert_eq!(iq.len(), 32);
}

#[test]
fn test_ook_bytes() {
    let bytes = vec![0xAA]; // 10101010
    let config = AskConfig {
        baud_rate: 1000.0,
        sample_rate: 1000,
        high_level: 0.9,
        low_level: 0.0,
        mode: AskMode::Ook,
        carrier_freq_hz: 0.0,
    };
    let iq = modulate_ook_bytes(&bytes, &config);
    assert_eq!(iq.len(), 8);
    assert_eq!(iq[0].0, 0.9);
    assert_eq!(iq[1].0, 0.0);
}
