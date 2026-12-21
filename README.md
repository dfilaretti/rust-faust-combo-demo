## Build the DSP

faust --check-table 0 --timeout 0 --process-name process -lang rust --architecture-dir shared/faust -a arch.rs -o src/dsp/generated/dsp.rs --class-name DSP_Output -dlt 65536 src/dsp/tremolo.dsp

## Build plugin 

cargo nice-plug bundle my_plugin