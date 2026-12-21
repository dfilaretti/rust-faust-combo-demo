#![allow(warnings)]
#![allow(approx_constant)]

pub mod modules {
    // Have to wrap these separately because Faust is creating a mod in each named "ffi"
    // The two "ffi" modules conflict if they're together...
    pub mod output {
        include!("generated/dsp.rs");
    }
    pub use faust_types::ParamIndex;
    pub use output::DSP_Output;
}
