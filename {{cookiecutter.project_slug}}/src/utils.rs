use fundsp::prelude::*;
use funutd::*;

use crate::dsp;

#[derive(Clone)]
pub struct PluginData {
    pub adsr: [Shared; 4],
    pub noise_freq: Shared,
    pub noise_mix: Shared,
    pub rand: (Shared, Rnd),
    pub rev_param: [Shared; 5],
}

impl PluginData {
    pub fn new() -> Self {
        PluginData {
            adsr: [shared(0.1), shared(0.1), shared(1.0), shared(0.1)],
            noise_freq: shared(1.0),
            noise_mix: shared(0.0),
            rand: (shared(0.0), Rnd::new()),
            rev_param: [
                shared(10.0),
                shared(0.667),
                shared(0.3),
                shared(0.5),
                shared(8000.0),
            ],
        }
    }
}

//VoiceStruct

#[derive(Clone)]
pub struct Voice(pub An<Unit<U0, U3>>);

impl Voice {
    pub fn process(&mut self, size: usize, input: &BufferRef, output: &mut BufferMut) {
        self.0.process(size, input, output);
    }
}

//midi structs
#[derive(Clone)]
pub struct PlugMidiData {
    pub should_die: bool,
    pub index: u8,
    pub channel: u8,
    pub velocity: u8,
    pub input: Shared,
    pub voice: Voice,
}

impl PlugMidiData {
    pub fn new(_channel: u8, index: u8, _velocity: u8, plugindata: &PluginData) -> Self {
        let mut mididata = PlugMidiData {
            should_die: false,
            index,
            channel: 0,
            velocity: 0,
            input: shared(0.0),
            voice: dsp::create_default(48000.0),
        };
        mididata.voice = dsp::create_voice(
            mididata.index,
            &mididata.input,
            48000.0,
            &plugindata.noise_mix,
            &plugindata.rand.0,
            &plugindata.rev_param,
            &plugindata.adsr,
        );
        return mididata;
    }

    pub fn should_die(&self) -> bool {
        self.should_die
    }
}
