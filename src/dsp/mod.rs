#![allow(warnings)]
#![allow(approx_constant)]

pub mod modules {
    pub mod output {
        include!("generated/dsp.rs");
    }
    pub use faust_types::ParamIndex;
    pub use output::DSP_Output;
}
