# A Simple Audio Plugin Made with Rust and Faust

<p align="center">
  <img src="img/pic.png" alt="The best plugin ever made!!" width="400">
</p>

A small tremolo plugin built using:

- **Rust** as the implementation language
- **nice-plug** the plugin framework
- **egui** for the GUI
- **Faust** for DSP 

For more details, see this [blog post](https://danielefilaretti.com/rust-faust-audio-plugin/).

## Build

### Build the DSP (optional)

The generated DSP is already included, so you can skip this step if you just
want to build the plugin. To regenerate it with Faust, run:

```sh
faust -lang rust -a src/dsp/arch.rs -o src/dsp/generated/dsp.rs --class-name DSP_Output src/dsp/tremolo.dsp
```

### Build the plugin

```sh
cargo nice-plug bundle my_plugin
```

The bundled plugins appear in `target/bundled/`.

## Test the Plugin

Use a DAW or another audio host. For example, in Ableton:

1. Open your DAW's plugin settings.
2. Add `target/bundled/` as a custom plugin folder.
3. Rescan for plugins.

This lets the DAW find the plugin directly from the build folder, so you can
avoid copying it into the system plugin directory each time.