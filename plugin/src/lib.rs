pub mod bridge;
mod editor;
pub mod engine;
pub mod params;
pub mod presets;

use engine::Engine;
use nice_plug::prelude::*;
use params::ShriekerParams;
use serde_json::json;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::Arc;

static PAGE: editor::Page = editor::Page {
    title: "Shrieker",
    size: (680, 520),
    html: include_str!("../../ui/index.html"),
    version: match option_env!("PLUGIN_VERSION") {
        Some(version) => version,
        None => env!("CARGO_PKG_VERSION"),
    },
    background: (27, 26, 25, 255),
    dev_url_var: "SHRIEKER_UI_URL",
};

/// What the spark shows, shared from the audio thread with the editor.
#[derive(Default)]
struct Meter {
    /// The loudest the feedback got since the editor last looked, as f32
    /// bits. Positive floats' bits sort like the floats, so `fetch_max`
    /// keeps the peak.
    peak: AtomicU32,
    /// Each loop's weight in tenths, the main harmonic first.
    arcs: [AtomicU32; 3],
    /// Chirps since the editor last looked.
    chirps: AtomicU32,
}

pub struct Shrieker {
    params: Arc<ShriekerParams>,
    engine: Engine,
    meter: Arc<Meter>,
}

impl Default for Shrieker {
    fn default() -> Self {
        Self {
            params: Arc::new(ShriekerParams::default()),
            engine: Engine::new(48_000.0),
            meter: Arc::new(Meter::default()),
        }
    }
}

impl Plugin for Shrieker {
    const NAME: &'static str = "Shrieker";
    const VENDOR: &'static str = "Daniel Marino";
    const URL: &'static str = "";
    const EMAIL: &'static str = "";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");

    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[AudioIOLayout {
        main_input_channels: NonZeroU32::new(2),
        main_output_channels: NonZeroU32::new(2),
        ..AudioIOLayout::const_default()
    }];

    type Editor = editor::WebEditor;
    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    fn editor(&mut self, _executor: AsyncExecutor<Self>) -> Option<Self::Editor> {
        let meter = self.meter.clone();
        let sent = AtomicU64::new(u64::MAX);
        let feed: editor::Feed = Arc::new(move || {
            let level = (f32::from_bits(meter.peak.swap(0, Ordering::Relaxed)) * 100.0).round() as u32;
            let arcs = meter.arcs.each_ref().map(|a| a.load(Ordering::Relaxed));
            let chirps = meter.chirps.swap(0, Ordering::Relaxed);
            let state = arcs.iter().fold(level as u64, |s, &a| s << 8 | a as u64);
            let changed = sent.swap(state, Ordering::Relaxed) != state;
            (changed || chirps > 0).then(|| {
                json!({
                    "type": "meter",
                    "level": level as f32 / 100.0,
                    "arcs": arcs.map(|a| a as f32 / 10.0),
                    "chirps": chirps,
                })
            })
        });
        Some(editor::WebEditor::new(&PAGE, self.params.clone()).with_presets(presets::json()).with_feed(feed))
    }

    fn activate(
        &mut self,
        _layout: &AudioIOLayout,
        buffer_config: &BufferConfig,
        _context: &mut impl ActivateContext<Self>,
    ) -> bool {
        if self.engine.sample_rate() != buffer_config.sample_rate {
            self.engine = Engine::new(buffer_config.sample_rate);
        }
        self.reset();
        true
    }

    fn reset(&mut self) {
        self.engine.set(self.params.settings());
        self.engine.reset();
    }

    fn process(
        &mut self,
        buffer: &mut Buffer,
        _aux: &mut AuxiliaryBuffers,
        _context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        self.engine.set(self.params.settings());
        if let [left, right] = buffer.as_slice() {
            self.engine.process(left, right);
        }
        self.meter.peak.fetch_max((self.engine.feedback_peak() as f32).to_bits(), Ordering::Relaxed);
        for (arc, weight) in self.meter.arcs.iter().zip(self.engine.voice_weights()) {
            arc.store((weight * 10.0).round() as u32, Ordering::Relaxed);
        }
        self.meter.chirps.fetch_add(self.engine.chirps(), Ordering::Relaxed);
        ProcessStatus::Normal
    }
}

impl ClapPlugin for Shrieker {
    const CLAP_ID: &'static str = "com.iamdanielmarino.shrieker";
    const CLAP_DESCRIPTION: Option<&'static str> =
        Some("Guitar feedback that blooms, chirps, squabbles and jumps harmonics.");
    const CLAP_MANUAL_URL: Option<&'static str> = None;
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = &[ClapFeature::AudioEffect, ClapFeature::Stereo];
}

impl Vst3Plugin for Shrieker {
    const VST3_CLASS_ID: [u8; 16] = *b"ShriekerDanielMa";
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] = &[Vst3SubCategory::Fx];
}

nice_export_clap!(Shrieker);
nice_export_vst3!(Shrieker);
