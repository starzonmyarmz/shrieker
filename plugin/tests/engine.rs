mod support;

use shrieker::engine::{Engine, PitchTracker, Settings};

const SR: f32 = 48_000.0;

/// Squabble, chirp and mess off, so the feedback is one steady loop.
const SIMPLE: Settings = Settings {
    bloom: 0.3,
    harmonic: 2,
    squabble: 0.0,
    chirp: 0.0,
    mess: 0.0,
    choke: 0.0,
    hang: false,
    hang_time: 4.0,
    level: 0.6,
    blend: 1.0,
    stomp: true,
};

/// Runs mono input through the engine in `block`-sized chunks and returns
/// the left output. The engine starts at `settings`.
fn render_blocks(input: &[f32], settings: Settings, block: usize) -> Vec<f32> {
    let mut engine = Engine::new(SR);
    engine.set(settings);
    engine.reset();
    let mut left = input.to_vec();
    let mut right = input.to_vec();
    for (l, r) in left.chunks_mut(block).zip(right.chunks_mut(block)) {
        engine.process(l, r);
    }
    left
}

fn render(input: &[f32], settings: Settings) -> Vec<f32> {
    render_blocks(input, settings, 512)
}

fn wet(input: &[f32], output: &[f32]) -> Vec<f64> {
    output.iter().zip(input).map(|(o, i)| (o - i) as f64).collect()
}

fn rms(x: &[f64]) -> f64 {
    (x.iter().map(|v| v * v).sum::<f64>() / x.len() as f64).sqrt()
}

/// The power of `x` at `hz`.
fn goertzel(x: &[f64], hz: f64) -> f64 {
    let w = 2.0 * std::f64::consts::PI * hz / SR as f64;
    let c = 2.0 * w.cos();
    let (mut s1, mut s2) = (0.0, 0.0);
    for &v in x {
        let s = v + c * s1 - s2;
        s2 = s1;
        s1 = s;
    }
    s1 * s1 + s2 * s2 - c * s1 * s2
}

#[test]
fn default_feedback_matches_golden() {
    let input = support::tone(110.0, 1.5, SR);
    support::check_golden("default-feedback", &render(&input, Settings::default()), SR as u32);
}

#[test]
fn hang_matches_golden() {
    let mut input = support::tone(110.0, 0.4, SR);
    input.resize(input.len() + (0.6 * SR) as usize, 0.0);
    input.extend(support::tone(146.8, 0.4, SR));
    input.resize(input.len() + (2.6 * SR) as usize, 0.0);
    let settings = Settings { hang: true, hang_time: 2.0, ..Settings::default() };
    support::check_golden("hang", &render(&input, settings), SR as u32);
}

#[test]
fn tracker_finds_the_played_note() {
    for hz in [82.4, 110.0, 196.0, 659.3] {
        let mut tracker = PitchTracker::new(SR as f64);
        let found = support::tone(hz, 0.3, SR).iter().filter_map(|&x| tracker.push(x as f64)).last().unwrap();
        assert!((found / hz - 1.0).abs() < 0.01, "{hz} Hz tracked as {found} Hz");
    }
}

#[test]
fn silence_stays_silent() {
    let input = vec![0.0; SR as usize];
    assert!(render(&input, Settings { mess: 1.0, chirp: 1.0, ..Settings::default() }).iter().all(|&x| x == 0.0));
}

#[test]
fn held_note_blooms_on_the_chosen_harmonic() {
    let input = support::tone(110.0, 2.0, SR);
    let tail = &wet(&input, &render(&input, SIMPLE))[input.len() * 3 / 4..];
    assert!(rms(tail) > 0.05, "feedback too quiet: {}", rms(tail));
    let octave = goertzel(tail, 220.0);
    assert!(octave > 10.0 * goertzel(tail, 110.0), "root is louder than the octave");
    assert!(octave > 10.0 * goertzel(tail, 330.0), "the 3rd harmonic is louder than the octave");
}

#[test]
fn mess_distorts_the_feedback_harder() {
    let input = support::tone(110.0, 2.0, SR);
    let grit = |mess: f64| {
        let tail = &wet(&input, &render(&input, Settings { mess, ..SIMPLE }))[input.len() * 3 / 4..];
        goertzel(tail, 660.0) / goertzel(tail, 220.0)
    };
    let (clean, messy) = (grit(0.0), grit(0.6));
    assert!(messy > 1.3 * clean, "clean {clean}, messy {messy}");
}

#[test]
fn feedback_takes_bloom_to_swell_in() {
    let input = support::tone(110.0, 2.0, SR);
    let out = wet(&input, &render(&input, Settings { bloom: 1.5, ..SIMPLE }));
    let early = rms(&out[..(0.3 * SR) as usize]);
    let late = rms(&out[(1.6 * SR) as usize..]);
    assert!(late > 4.0 * early, "early {early}, late {late}");
}

#[test]
fn muting_the_strings_stops_the_feedback() {
    let mut input = support::tone(110.0, 1.5, SR);
    input.resize(input.len() + SR as usize / 2, 0.0);
    let out = render(&input, Settings::default());
    let tail: Vec<f64> = out[out.len() - (0.2 * SR) as usize..].iter().map(|&x| x as f64).collect();
    assert!(rms(&tail) < 1e-4, "still ringing: {}", rms(&tail));
}

/// A note held for `note` seconds, then `gap` seconds of silence.
fn note_then_gap(note: f64, gap: f64) -> Vec<f32> {
    let mut input = support::tone(110.0, note, SR);
    input.resize(input.len() + (gap * SR as f64) as usize, 0.0);
    input
}

fn rms_between(x: &[f32], from: f32, to: f32) -> f64 {
    let x: Vec<f64> = x[(from * SR) as usize..(to * SR) as usize].iter().map(|&v| v as f64).collect();
    rms(&x)
}

#[test]
fn hang_keeps_the_feedback_going_after_you_stop() {
    let input = note_then_gap(1.0, 1.5);
    let out = render(&input, Settings { hang: true, ..Settings::default() });
    let gap = rms_between(&out, 1.5, 2.5);
    assert!(gap > 0.02, "feedback died in the gap: {gap}");
}

#[test]
fn hang_fades_out_over_hang_time() {
    let input = note_then_gap(1.0, 2.0);
    let out = render(&input, Settings { hang: true, hang_time: 0.8, ..Settings::default() });
    let tail = rms_between(&out, 2.8, 3.0);
    assert!(tail < 1e-4, "still ringing: {tail}");
}

#[test]
fn hang_time_still_ends_the_feedback_over_pickup_hiss() {
    let mut input = note_then_gap(1.0, 4.0);
    let mut seed: u64 = 0x2545_f491_4f6c_dd1d;
    for x in &mut input {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        *x += ((seed >> 11) as f64 / (1u64 << 53) as f64 * 6e-4 - 3e-4) as f32;
    }
    let out = render(&input, Settings { hang: true, hang_time: 1.0, ..Settings::default() });
    let tail = rms(&wet(&input[(4.0 * SR) as usize..], &out[(4.0 * SR) as usize..]));
    assert!(tail < 1e-4, "still ringing over the hiss: {tail}");
}

#[test]
fn hang_blooms_into_the_gap_after_a_short_note() {
    let input = note_then_gap(0.15, 2.0);
    let out = render(&input, Settings { hang: true, bloom: 0.6, ..SIMPLE });
    let during = rms(&wet(&input[..(0.15 * SR) as usize], &out[..(0.15 * SR) as usize]));
    let gap = rms_between(&out, 0.8, 1.2);
    assert!(gap > 4.0 * during, "during the note {during}, in the gap {gap}");
}

#[test]
fn feedback_peak_follows_the_feedback() {
    let mut engine = Engine::new(SR);
    let mut silence = vec![0.0; 512];
    engine.process(&mut silence.clone(), &mut silence);
    assert_eq!(engine.feedback_peak(), 0.0);

    let mut input = support::tone(110.0, 2.0, SR);
    input.truncate(input.len() / 512 * 512);
    let mut left = input.clone();
    let mut right = input.clone();
    let mut peak = 0.0;
    for (l, r) in left.chunks_mut(512).zip(right.chunks_mut(512)) {
        engine.process(l, r);
        peak = engine.feedback_peak();
    }
    let tail = wet(&input[input.len() - 512..], &left[left.len() - 512..]);
    let loudest = tail.iter().fold(0.0f64, |m, x| m.max(x.abs()));
    assert!(peak > 0.05);
    assert!((peak - loudest).abs() < 1e-6, "peak {peak}, loudest {loudest}");
}

#[test]
fn spark_feed_follows_the_loops_and_chirps() {
    let input = support::tone(110.0, 2.0, SR);
    let run = |settings: Settings| {
        let mut engine = Engine::new(SR);
        engine.set(settings);
        engine.reset();
        let (mut chirps, mut weights) = (0, [0.0; 3]);
        for block in input.chunks(512) {
            let (mut l, mut r) = (block.to_vec(), block.to_vec());
            engine.process(&mut l, &mut r);
            chirps += engine.chirps();
            weights = engine.voice_weights();
        }
        (chirps, weights)
    };
    let (chirps, weights) = run(SIMPLE);
    assert_eq!(chirps, 0);
    assert!(weights[0] > 0.99 && weights[1] < 0.01 && weights[2] < 0.01, "{weights:?}");
    let (chirps, weights) = run(Settings { chirp: 1.0, squabble: 1.0, ..SIMPLE });
    assert!(chirps > 0);
    assert!(weights.iter().filter(|&&w| w > 0.2).count() >= 2, "{weights:?}");
}

#[test]
fn block_size_does_not_change_the_sound() {
    let input = support::tone(110.0, 0.5, SR);
    assert_eq!(render_blocks(&input, Settings::default(), 64), render_blocks(&input, Settings::default(), 512));
}

#[test]
fn no_blend_passes_input_through() {
    let input = support::tone(110.0, 1.0, SR);
    let out = render(&input, Settings { blend: 0.0, ..Settings::default() });
    assert_eq!(out, input);
}

#[test]
fn half_blend_sits_between_dry_and_wet() {
    let input = support::tone(110.0, 1.0, SR);
    let full = render(&input, Settings::default());
    let half = render(&input, Settings { blend: 0.5, ..Settings::default() });
    for ((h, f), d) in half.iter().zip(&full).zip(&input) {
        assert!((h - (d + f) / 2.0).abs() < 1e-6);
    }
}

#[test]
fn stomp_off_fades_to_the_dry_signal() {
    let input = support::tone(110.0, 1.0, SR);
    let mut engine = Engine::new(SR);
    let mut left = input.clone();
    let mut right = input.clone();
    for (l, r) in left.chunks_mut(512).zip(right.chunks_mut(512)) {
        engine.process(l, r);
    }
    engine.set(Settings { stomp: false, ..Settings::default() });
    let mut left = input.clone();
    let mut right = input.clone();
    for (l, r) in left.chunks_mut(512).zip(right.chunks_mut(512)) {
        engine.process(l, r);
    }
    let tail = input.len() / 2;
    assert_eq!(left[tail..], input[tail..]);
}
