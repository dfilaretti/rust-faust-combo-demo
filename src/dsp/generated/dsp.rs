/* ------------------------------------------------------------
name: "tremolo"
Code generated with Faust 2.95.5 (https://faust.grame.fr)
Compilation options: -a src/dsp/arch.rs -lang rust -fpga-mem-th 4 -ct 1 -cn DSP_Output -es 1 -mcd 16 -mdd 1024 -mdy 33 -single -ftz 0
------------------------------------------------------------ */
use faust_types::*;
pub type FaustFloat = F32;



#[repr(C)]
pub struct DSP_Output {
	fHslider0: FaustFloat,
	iVec1: [i32;2],
	fSampleRate: i32,
	fConst0: F32,
	fHslider1: FaustFloat,
	iRec2: [i32;2],
	iRec1: [i32;2],
}



pub struct DSP_OutputSIG0 {
	iVec0: [i32;2],
	iRec0: [i32;2],
	fSampleRate: i32,
}

impl DSP_OutputSIG0 {
	
	fn get_num_inputsDSP_OutputSIG0(&self) -> i32 {
		return 0;
	}
	fn get_num_outputsDSP_OutputSIG0(&self) -> i32 {
		return 1;
	}
	
	pub fn instance_initDSP_OutputSIG0(&mut self, sample_rate: i32) {
		self.fSampleRate = sample_rate;
		for l0 in 0..2 {
			self.iVec0[l0 as usize] = 0;
		}
		for l1 in 0..2 {
			self.iRec0[l1 as usize] = 0;
		}
	}
	
	pub fn fillDSP_OutputSIG0(&mut self, count: i32, table: &mut[F32]) {
		for i1 in 0..count {
			self.iVec0[0] = 1;
			self.iRec0[0] = (i32::wrapping_add(self.iVec0[1], self.iRec0[1])) % 65536;
			table[i1 as usize] = F32::sin(9.58738e-05 * (self.iRec0[0]) as F32);
			self.iVec0[1] = self.iVec0[0];
			self.iRec0[1] = self.iRec0[0];
		}
	}

}


pub fn newDSP_OutputSIG0() -> DSP_OutputSIG0 { 
	DSP_OutputSIG0 {
		iVec0: [0;2],
		iRec0: [0;2],
		fSampleRate: 0,
	}
}
static ftbl0DSP_OutputSIG0: std::sync::RwLock<[F32;65536]>  = std::sync::RwLock::new([0.0;65536]);
pub const FAUST_INPUTS: usize = 1;
pub const FAUST_OUTPUTS: usize = 1;
pub const FAUST_ACTIVES: usize = 2;
pub const FAUST_PASSIVES: usize = 0;
pub const FAUST_SOUNDFILES: usize = 0;

impl DSP_Output {
		
	pub fn new() -> DSP_Output { 
		DSP_Output {
			fHslider0: 0.0,
			iVec1: [0;2],
			fSampleRate: 0,
			fConst0: 0.0,
			fHslider1: 0.0,
			iRec2: [0;2],
			iRec1: [0;2],
		}
	}
	pub fn metadata(&self, m: &mut dyn Meta) { 
		m.declare("basics.lib/name", r"Faust Basic Element Library");
		m.declare("basics.lib/version", r"1.23.10");
		m.declare("compile_options", r"-a src/dsp/arch.rs -lang rust -fpga-mem-th 4 -ct 1 -cn DSP_Output -es 1 -mcd 16 -mdd 1024 -mdy 33 -single -ftz 0");
		m.declare("filename", r"tremolo.dsp");
		m.declare("maths.lib/author", r"GRAME");
		m.declare("maths.lib/copyright", r"GRAME");
		m.declare("maths.lib/license", r"LicenseRef-LGPL-2.1-or-later-with-Faust-exception");
		m.declare("maths.lib/name", r"Faust Math Library");
		m.declare("maths.lib/version", r"2.9.6");
		m.declare("name", r"tremolo");
		m.declare("oscillators.lib/name", r"Faust Oscillator Library");
		m.declare("oscillators.lib/version", r"1.9.6");
		m.declare("platform.lib/name", r"Generic Platform Library");
		m.declare("platform.lib/version", r"1.3.2");
	}

	pub fn get_sample_rate(&self) -> i32 { self.fSampleRate as i32}
	
	pub fn class_init(sample_rate: i32) {
		// Obtaining locks on 1 static var(s)
		let mut ftbl0DSP_OutputSIG0_guard = ftbl0DSP_OutputSIG0.write().unwrap();
		let mut sig0: DSP_OutputSIG0 = newDSP_OutputSIG0();
		sig0.instance_initDSP_OutputSIG0(sample_rate);
		sig0.fillDSP_OutputSIG0(65536, ftbl0DSP_OutputSIG0_guard.as_mut());
	}
	pub fn instance_reset_params(&mut self) {
		self.fHslider0 = (0.5) as FaustFloat;
		self.fHslider1 = (5.0) as FaustFloat;
	}
	pub fn instance_clear(&mut self) {
		for l2 in 0..2 {
			self.iVec1[l2 as usize] = 0;
		}
		for l3 in 0..2 {
			self.iRec2[l3 as usize] = 0;
		}
		for l4 in 0..2 {
			self.iRec1[l4 as usize] = 0;
		}
	}
	pub fn instance_constants(&mut self, sample_rate: i32) {
		// Obtaining locks on 1 static var(s)
		let ftbl0DSP_OutputSIG0_guard = ftbl0DSP_OutputSIG0.read().unwrap();
		self.fSampleRate = sample_rate;
		self.fConst0 = 1.0 / F32::min(1.92e+05, F32::max(5e+01, (self.fSampleRate) as F32));
	}
	pub fn instance_init(&mut self, sample_rate: i32) {
		self.instance_constants(sample_rate);
		self.instance_reset_params();
		self.instance_clear();
	}
	pub fn init(&mut self, sample_rate: i32) {
		DSP_Output::class_init(sample_rate);
		self.instance_init(sample_rate);
	}
	
	pub fn build_user_interface(&self, ui_interface: &mut dyn UI<FaustFloat>) {
		Self::build_user_interface_static(ui_interface);
	}
	
	pub fn build_user_interface_static(ui_interface: &mut dyn UI<FaustFloat>) {
		ui_interface.open_vertical_box("tremolo");
		ui_interface.add_horizontal_slider("Amount", ParamIndex(0), 0.5, 0.0, 1.0, 0.01);
		ui_interface.declare(Some(ParamIndex(1)), "unit", "Hz");
		ui_interface.add_horizontal_slider("Speed", ParamIndex(1), 5.0, 0.1, 2e+01, 0.01);
		ui_interface.close_box();
	}
	
	pub fn get_param(&self, param: ParamIndex) -> Option<FaustFloat> {
		match param.0 {
			0 => Some(self.fHslider0),
			1 => Some(self.fHslider1),
			_ => None,
		}
	}
	
	pub fn set_param(&mut self, param: ParamIndex, value: FaustFloat) {
		match param.0 {
			0 => { self.fHslider0 = value }
			1 => { self.fHslider1 = value }
			_ => {}
		}
	}
	
	pub fn compute(
		&mut self,
		count: usize,
		inputs: &[impl AsRef<[FaustFloat]>],
		outputs: &mut[impl AsMut<[FaustFloat]>],
	) {
		
		// Obtaining locks on 1 static var(s)
		let ftbl0DSP_OutputSIG0_guard = ftbl0DSP_OutputSIG0.read().unwrap();
		let [inputs0, .. ] = inputs.as_ref() else { panic!("wrong number of input buffers"); };
		let inputs0 = inputs0.as_ref()[..count].iter();
		let [outputs0, .. ] = outputs.as_mut() else { panic!("wrong number of output buffers"); };
		let outputs0 = outputs0.as_mut()[..count].iter_mut();
		let mut fSlow0: F32 = (self.fHslider0) as F32;
		let mut fSlow1: F32 = 1.0737418e+09 * self.fConst0 * (self.fHslider1) as F32;
		let mut fSlow2: F32 = F32::floor(fSlow1);
		let mut iSlow3: i32 = (fSlow2) as i32;
		let mut iSlow4: i32 = (16777216.0 * (fSlow1 - fSlow2)) as i32;
		let zipped_iterators = inputs0.zip(outputs0);
		for (input0, output0) in zipped_iterators {
			self.iVec1[0] = 1;
			let mut iTemp0: i32 = i32::wrapping_sub(1, self.iVec1[1]);
			let mut iTemp1: i32 = i32::wrapping_add(iSlow4, self.iRec2[1]);
			self.iRec2[0] = (if iTemp0 != 0 {0} else {iTemp1 & 16777215});
			self.iRec1[0] = (if iTemp0 != 0 {0} else {(i32::wrapping_add(iSlow3, i32::wrapping_add(self.iRec1[1], iTemp1 >> 24))) & 1073741823});
			*output0 = ((*input0) as F32 * (1.0 + fSlow0 * (-1.0 + 0.5 * (1.0 + ftbl0DSP_OutputSIG0_guard[(core::cmp::max(0, core::cmp::min((0.00390625 * (self.iRec1[0] >> 6) as F32) as i32, 65535))) as usize])))) as FaustFloat;
			self.iVec1[1] = self.iVec1[0];
			self.iRec2[1] = self.iRec2[0];
			self.iRec1[1] = self.iRec1[0];
		}
		
	}

}

#[cfg(not(target_arch = "wasm32"))] // Compile ffi bindings only on non-wasm targets
mod ffi {
	use core::ffi::{c_float, c_double};
	// Conditionally compile the link attribute only on non-Windows platforms
	#[cfg_attr(not(target_os = "windows"), link(name = "m"))]
	unsafe extern "C" {
		pub fn remainderf(from: c_float, to: c_float) -> c_float;
		pub fn rintf(val: c_float) -> c_float;
		pub fn rint(val: c_double) -> c_double;
	}
}
fn remainderf(from: f32, to: f32) -> f32 {
	#[cfg(not(target_arch = "wasm32"))] // non-wasm targets use ffi bindings
	unsafe { ffi::remainderf(from, to) }
	#[cfg(target_arch = "wasm32")] // wasm relies on libm
	libm::remainderf(from, to)
}
fn rintf(val: f32) -> f32 {
	#[cfg(not(target_arch = "wasm32"))] // non-wasm targets use ffi bindings
	unsafe { ffi::rintf(val) }
	#[cfg(target_arch = "wasm32")] // wasm relies on libm
	libm::rintf(val)
}
fn rint(val: f64) -> f64 {
	#[cfg(not(target_arch = "wasm32"))] // non-wasm targets use ffi bindings
	unsafe { ffi::rint(val) }
	#[cfg(target_arch = "wasm32")] // wasm relies on libm
	libm::rint(val)
}

impl FaustDsp for DSP_Output {
	type T = FaustFloat;
	fn new() -> Self where Self: Sized {
		Self::new()
	}
	fn metadata(&self, m: &mut dyn Meta) {
		self.metadata(m)
	}
	fn get_sample_rate(&self) -> i32 {
		self.get_sample_rate()
	}
	fn get_num_inputs(&self) -> i32 {
		FAUST_INPUTS as i32
	}
	fn get_num_outputs(&self) -> i32 {
		FAUST_OUTPUTS as i32
	}
	fn class_init(sample_rate: i32) where Self: Sized {
		Self::class_init(sample_rate);
	}
	fn instance_reset_params(&mut self) {
		self.instance_reset_params()
	}
	fn instance_clear(&mut self) {
		self.instance_clear()
	}
	fn instance_constants(&mut self, sample_rate: i32) {
		self.instance_constants(sample_rate)
	}
	fn instance_init(&mut self, sample_rate: i32) {
		self.instance_init(sample_rate)
	}
	fn init(&mut self, sample_rate: i32) {
		self.init(sample_rate)
	}
	fn build_user_interface(&self, ui_interface: &mut dyn UI<Self::T>) {
		self.build_user_interface(ui_interface)
	}
	fn build_user_interface_static(ui_interface: &mut dyn UI<Self::T>) where Self: Sized {
		Self::build_user_interface_static(ui_interface);
	}
	fn get_param(&self, param: ParamIndex) -> Option<Self::T> {
		self.get_param(param)
	}
	fn set_param(&mut self, param: ParamIndex, value: Self::T) {
		self.set_param(param, value)
	}
	fn compute(&mut self, count: i32, inputs: &[&[Self::T]], outputs: &mut [&mut [Self::T]]) {
		self.compute(count as usize, inputs, outputs)
	}
}
