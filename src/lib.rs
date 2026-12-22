use nice_plug::prelude::*;
use std::cell::RefCell;
use std::sync::Arc;

// GUI stuff
use egui::{Margin, Vec2};
use nice_plug::{context::gui::GuiContext, editor::dpi::LogicalSize};
use nice_plug_egui::{
    EguiEditor, EguiEditorState, EguiNiceSettings, NiceEguiApp, RepaintNotifier,
    create_egui_editor, resizable_window::ResizableWindow, widgets,
};

const MIN_WINDOW_SIZE: LogicalSize<f32> = LogicalSize::new(300.0, 300.0);
const RESIZE_HINT: ResizeHint = ResizeHint::resizable().with_min_logical_size(MIN_WINDOW_SIZE);
const INITIAL_ZOOM_FACTOR: f32 = 1.0;

mod dsp;

/// Here you can store any state you need for your GUI.
///
/// This state persists across editor openings.
pub struct MyPluginEditor {
    open_state: Option<OpenEditorState>,
    zoom_factor: f32,
    track_info: Option<TrackInfo>,
    params: Arc<MyPluginParams>,
}

/// Editor-related state that only exists while an editor window is open.
struct OpenEditorState {
    _egui_ctx: egui::Context,
    nice_gui_ctx: GuiContext,
}

impl OpenEditorState {
    fn new(egui_ctx: egui::Context, nice_gui_ctx: GuiContext) -> Self {
        Self {
            _egui_ctx: egui_ctx,
            nice_gui_ctx,
        }
    }
}

impl NiceEguiApp for MyPluginEditor {
    fn build(
        &mut self,
        egui_ctx: egui::Context,
        nice_gui_ctx: GuiContext,
        _frame: &mut nice_plug_egui::Frame,
    ) -> Result<(), nice_plug_egui::baseview::HandlerError> {
        self.open_state = Some(OpenEditorState::new(egui_ctx, nice_gui_ctx));
        Ok(())
    }

    /// Called when the editor is closed. This is needed because the plugin editor window
    /// can be opened and closed multiple times.
    ///
    /// If your app holds onto an `egui::Context` context, then all copies of that context
    /// should be dropped so that egui can properly clean up.
    fn editor_closed(&mut self) {
        self.open_state = None;
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut nice_plug_egui::Frame) {
        let Some(state) = self.open_state.as_mut() else {
            return;
        };

        let setter = state.nice_gui_ctx.param_setter();

        ResizableWindow::new("res-wind")
            .min_size(Vec2::new(MIN_WINDOW_SIZE.width, MIN_WINDOW_SIZE.height))
            .show(ui, |ui| {
                egui::Frame::new()
                    .inner_margin(Margin::same(5))
                    .show(ui, |ui| {
                        // Display the track information
                        let track_info = self.track_info.clone().unwrap_or_default();
                        let name = track_info.name();
                        if name.is_empty() {
                            ui.label("Track name: (unknown)");
                        } else {
                            ui.label(format!("Track name: {name}"));
                        }
                        if let Some(color) = track_info.color() {
                            let (r, g, b, a) = color.rgba();

                            ui.horizontal(|ui| {
                                ui.label("Track color: ");
                                let (rect, _response) = ui.allocate_exact_size(
                                    egui::vec2(16.0, 16.0),
                                    egui::Sense::hover(),
                                );

                                ui.painter().rect_filled(
                                    rect,
                                    2.0,
                                    egui::Color32::from_rgba_unmultiplied(r, g, b, a),
                                );
                            });
                        }

                        ui.label("Amount");
                        ui.add(widgets::ParamSlider::for_param(
                            &self.params.amount,
                            &setter,
                        ));

                        ui.label("Frequency");
                        ui.add(widgets::ParamSlider::for_param(
                            &self.params.frequency,
                            &setter,
                        ));

                        let before = self.zoom_factor;
                        egui::ComboBox::from_label("zoom factor")
                            .selected_text(format!(
                                "{}%",
                                (self.zoom_factor * 100.0).round() as u32
                            ))
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut self.zoom_factor, 0.5, "50%");
                                ui.selectable_value(&mut self.zoom_factor, 0.75, "75%");
                                ui.selectable_value(&mut self.zoom_factor, 1.0, "100%");
                                ui.selectable_value(&mut self.zoom_factor, 1.25, "125%");
                                ui.selectable_value(&mut self.zoom_factor, 1.5, "150%");
                                ui.selectable_value(&mut self.zoom_factor, 1.75, "175%");
                                ui.selectable_value(&mut self.zoom_factor, 2.0, "200%");
                            });
                        if self.zoom_factor != before {
                            ui.set_zoom_factor(self.zoom_factor);
                        }
                    });
            });
    }

    fn track_info_changed(&mut self, info: TrackInfo) {
        self.track_info = Some(info);
    }
}

pub struct MyPlugin {
    params: Arc<MyPluginParams>,
    editor_state: Arc<EguiEditorState>,
    repaint_notifier: RepaintNotifier,
    dsp: RefCell<dsp::modules::DSP_Output>,
    initial_editor: Option<MyPluginEditor>,
}

#[derive(Params)]
struct MyPluginParams {
    #[id = "freq"]
    pub frequency: FloatParam,
    #[id = "amount"]
    pub amount: FloatParam,
}

impl Default for MyPluginParams {
    fn default() -> Self {
        Self {
            frequency: FloatParam::new(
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
        let params = Arc::new(MyPluginParams::default());

        let initial_editor = MyPluginEditor {
            open_state: None,
            track_info: None,
            params: params.clone(),
            zoom_factor: INITIAL_ZOOM_FACTOR,
        };

        Self {
            params: params.clone(),
            editor_state: EguiEditorState::from_size(MIN_WINDOW_SIZE, INITIAL_ZOOM_FACTOR),
            repaint_notifier: RepaintNotifier::new(),
            dsp: RefCell::new(dsp::modules::DSP_Output::new()),
            initial_editor: Some(initial_editor),
        }
    }
}

impl Plugin for MyPlugin {
    const NAME: &'static str = "Tremolo";
    const VENDOR: &'static str = "Svarioman Labs";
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

    type Editor = EguiEditor<MyPluginEditor>;
    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Self::Editor> {
        create_egui_editor(
            self.editor_state.clone(),
            self.repaint_notifier.clone(),
            EguiNiceSettings::new().with_resize_hint(RESIZE_HINT),
            self.initial_editor.take().unwrap(),
        )
    }

    fn activate(
        &mut self,
        _audio_io_layout: &AudioIOLayout,
        buffer_config: &BufferConfig,
        _context: &mut impl ActivateContext<Self>,
    ) -> bool {
        let mut dsp = self.dsp.borrow_mut();
        dsp.init(buffer_config.sample_rate as i32);
        true
    }

    fn reset(&mut self) {
        let mut dsp = self.dsp.borrow_mut();
        dsp.instance_clear();
    }

    fn process(
        &mut self,
        buffer: &mut Buffer,
        _aux: &mut AuxiliaryBuffers,
        _context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        let mut dsp = self.dsp.borrow_mut();
        dsp.set_param(dsp::modules::ParamIndex(0), self.params.amount.value());
        dsp.set_param(dsp::modules::ParamIndex(1), self.params.frequency.value());

        for chan in buffer.iter_samples() {
            for sample in chan {
                let input = [*sample];
                let mut output = [0.0];
                dsp.compute(1, &[input.as_slice()], &mut [output.as_mut_slice()]);
                *sample = output[0];
            }
        }

        ProcessStatus::Normal
    }

    //fn deactivate(&mut self) {}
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
