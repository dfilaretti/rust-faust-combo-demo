use nice_plug::prelude::*;
use std::cell::RefCell;
use std::sync::Arc;

mod dsp;

pub struct MyPlugin {
    params: Arc<MyPluginParams>,
    dsp_output: RefCell<dsp::modules::DSP_Output>,
}

#[derive(Params)]
struct MyPluginParams {
    #[id = "freq"]
    pub freq: FloatParam,
    #[id = "amount"]
    pub amount: FloatParam,
}

impl Default for MyPluginParams {
    fn default() -> Self {
        Self {
            freq: FloatParam::new(
                "Freq",
                5.0,
                FloatRange::Linear {
                    min: 0.1,
                    max: 20.0,
                },
            )
            .with_smoother(SmoothingStyle::Logarithmic(50.0))
            .with_unit(" Hz")
            .with_value_to_string(formatters::v2s_f32_rounded(2)),
            amount: FloatParam::new("Amount", 0.5, FloatRange::Linear { min: 0.0, max: 1.0 })
                .with_smoother(SmoothingStyle::Logarithmic(50.0))
                .with_value_to_string(formatters::v2s_f32_percentage(0)),
        }
    }
}

impl Default for MyPlugin {
    fn default() -> Self {
        Self {
            params: Arc::new(MyPluginParams::default()),
            dsp_output: RefCell::new(dsp::modules::DSP_Output::new()),
        }
    }
}

impl Plugin for MyPlugin {
    const NAME: &'static str = "My Plugin";
    const VENDOR: &'static str = "Moist Plugins GmbH";
    const URL: &'static str = "https://youtu.be/dQw4w9WgXcQ";
    const EMAIL: &'static str = "info@example.com";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");

    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[
        AudioIOLayout {
            main_input_channels: NonZeroU32::new(2),
            main_output_channels: NonZeroU32::new(2),
            aux_input_ports: &[],
            aux_output_ports: &[],
            names: PortNames::const_default(),
        },
        AudioIOLayout {
            main_input_channels: NonZeroU32::new(1),
            main_output_channels: NonZeroU32::new(1),
            ..AudioIOLayout::const_default()
        },
    ];

    const MIDI_INPUT: MidiConfig = MidiConfig::None;
    const SAMPLE_ACCURATE_AUTOMATION: bool = true;

    type Editor = ();
    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    fn activate(
        &mut self,
        _audio_io_layout: &AudioIOLayout,
        buffer_config: &BufferConfig,
        _context: &mut impl ActivateContext<Self>,
    ) -> bool {
        let mut dsp = self.dsp_output.borrow_mut();
        dsp.init(buffer_config.sample_rate as i32);
        true
    }

    fn reset(&mut self) {
        let mut dsp = self.dsp_output.borrow_mut();
        dsp.instance_clear();
    }

    fn process(
        &mut self,
        buffer: &mut Buffer,
        _aux: &mut AuxiliaryBuffers,
        _context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        let mut dsp = self.dsp_output.borrow_mut();
        dsp.set_param(dsp::modules::ParamIndex(0), self.params.amount.value());
        dsp.set_param(dsp::modules::ParamIndex(1), self.params.freq.value());

        for channels in buffer.iter_samples() {
            for sample in channels {
                let input = [*sample];
                let mut output = [0.0];
                dsp.compute(1, &[input.as_slice()], &mut [output.as_mut_slice()]);
                *sample = output[0];
            }
        }

        ProcessStatus::Normal
    }

    fn deactivate(&mut self) {}
}

impl ClapPlugin for MyPlugin {
    const CLAP_ID: &'static str = "com.moist-plugins-gmbh.my-plugin";
    const CLAP_DESCRIPTION: Option<&'static str> = Some("My cool plugin");
    const CLAP_MANUAL_URL: Option<&'static str> = Some(Self::URL);
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = &[ClapFeature::AudioEffect, ClapFeature::Stereo];
}

impl Vst3Plugin for MyPlugin {
    const VST3_CLASS_ID: [u8; 16] = *b"MyMoistPlugin001";
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] =
        &[Vst3SubCategory::Fx, Vst3SubCategory::Tools];
}

nice_export_clap!(MyPlugin);
nice_export_vst3!(MyPlugin);
