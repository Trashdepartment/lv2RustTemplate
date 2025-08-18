use fundsp::numeric_array::NumericArray;
use utils::Voice;
// Use the prelude and the `wmidi` crate.
use fundsp::prelude::*;
use funutd::*;
use lv2::prelude::Map;
use lv2::prelude::*;

use std::array;
use wmidi::*;

use crate::utils::PlugMidiData;
mod dsp;
mod utils;
#[derive(PortCollection)]
pub struct Ports {
    midi: InputPort<AtomPort>,
    left_output: OutputPort<Audio>,
    right_output: OutputPort<Audio>,
    attack: InputPort<Control>,
    noise_mix: InputPort<Control>,
    noise_freq: InputPort<Control>,
    decay: InputPort<Control>,
    sustain: InputPort<Control>,
    release: InputPort<Control>,
    room_size: InputPort<Control>,
    reverb_time: InputPort<Control>,
    diffusion: InputPort<Control>,
    mod_speed: InputPort<Control>,
    filter_hz: InputPort<Control>,
}
// Now, an additional host feature is needed. A feature is something that
// implements the `Feature` trait and usually wraps a certain functionality of
// the host; In this case mapping URIs to URIDs. The discovery and validation of
// features is done by the framework.
#[derive(FeatureCollection)]
pub struct Features<'a> {
    map: LV2Map<'a>,
}
// Retrieving URIDs from the host isn't guaranteed to be real-time safe or even
// fast. Therefore, all URIDs that may be needed should be retrieved when the
// plugin is instantiated. The `URIDCollection` trait makes this easy: It
// provides a single method that creates an instance of itself from the mapping
// feature, which can also be generated using this `derive` macro.
#[derive(URIDCollection)]
pub struct URIDs {
    atom: AtomURIDCollection,
    midi: MidiURIDCollection,
    unit: UnitURIDCollection,
}

#[uri("https://luojunxiang/lv2/{{cookiecutter.project_name}}/plugin")]
pub struct {{cookiecutter.project_name}} {
    plugin_data: utils::PluginData,
    midi_data: [Option<PlugMidiData>; 128],
    program: u8,
    urids: URIDs,
    timestamp: i64,
}

impl Plugin for {{cookiecutter.project_name}} {
    type AudioFeatures = ();
    type InitFeatures = Features<'static>;
    type Ports = Ports;

    fn new(plugin_info: &PluginInfo, features: &mut Features<'static>) -> Option<Self> {
        let mut rand_tup = (shared(0.0), Rnd::new());
        let mut result = Self {
            plugin_data: utils::PluginData::new(),
            midi_data: [const { None }; 128],
            program: 0,
            urids: features.map.populate_collection()?,
            timestamp: 0,
        };

        Some(result)
    }

    fn run(&mut self, ports: &mut Ports, _: &mut (), _: u32) {
        let mut offset: usize = 0;
        let bufsize = ports.left_output.len();
        let buf_repeat_count = bufsize / 64;
        let mut midi_sequence = ports
            .midi
            .read(self.urids.atom.sequence, self.urids.unit.beat)
            .unwrap();
        //update params
        let adsr = [*ports.attack, *ports.decay, *ports.sustain, *ports.release];
        let noise_mix = *ports.noise_mix;
        let noise_freq = *ports.noise_freq;
        let rev_param = [
            *ports.room_size,
            *ports.reverb_time,
            *ports.diffusion,
            *ports.mod_speed,
            *ports.filter_hz,
        ];
        self.update_params(noise_mix, noise_freq, adsr, rev_param);
        //

        for i in 0..buf_repeat_count {
            for count in 0..64 {
                let message = match midi_sequence.next() {
                    Some((t, m)) => m.read(self.urids.midi.wmidi, ()),
                    _ => None,
                };
                if let Some(msg) = message {
                    match msg {
                        MidiMessage::NoteOn(_, n, _) => self.on_note(n as usize),
                        MidiMessage::NoteOff(_, n, _) => self.off_note(n as usize),
                        _ => {}
                    }
                } else {
                    continue;
                }
            }
            self.process(64, offset, &mut ports.left_output, &mut ports.right_output);

            offset += 64;
        }
    }

    // During it's runtime, the host might decide to deactivate the plugin. When the
    // plugin is reactivated, the host calls this method which gives the plugin an
    // opportunity to reset it's internal state.
    fn activate(&mut self, _features: &mut Features<'static>) {}
}

impl {{cookiecutter.project_name}} {
    // A function to write a chunk of output, to be called from `run()`. If the gate
    // is high, then the input will be passed through for this chunk, otherwise
    // silence is written.
    fn on_note(&mut self, midi: usize) {
        let mut mididata = utils::PlugMidiData::new(0, midi as u8, 0, &self.plugin_data);
        mididata.input.set(1.0);
        self.midi_data[midi] = Some(mididata);
    }
    fn off_note(&mut self, midi: usize) {
        if let Some(mididata) = &self.midi_data[midi] {
            mididata.input.set(-1.0);
        } else {
            println!("attempt to off a note that was never on");
        };
    }
    fn process(
        &mut self,
        count: usize,
        offset: usize,
        left_output: &mut [f32],
        right_output: &mut [f32],
    ) {
        let mut empty = [F32x::new([0.0; 8]); 64];
        let mut out_buffer = BufferMut::new(&mut empty);

        for i in 0..self.midi_data.len() {
            let mut left_buffer: Vec<f32>;
            let mut right_buffer: Vec<f32>;

            if let Some(mididata) = &mut self.midi_data[i] {
                match mididata.should_die() {
                    false => {
                        let voice = &mut mididata.voice;
                        voice.process(
                            count,
                            &BufferRef::new(&[F32x::new([0.0; 8]); 8]),
                            &mut out_buffer,
                        );
                        left_buffer = out_buffer
                            .channel(0)
                            .iter()
                            .flat_map(|x| x.to_array())
                            .collect();
                        right_buffer = out_buffer
                            .channel(1)
                            .iter()
                            .flat_map(|x| x.to_array())
                            .collect();
                    }
                    true => {
                        self.midi_data[i] = None;
                        continue;
                    }
                }
            } else {
                continue;
            }
            for index in 0..left_buffer.len() {
                left_output[offset + index] += left_buffer[index];
            }
            for index in 0..right_buffer.len() {
                right_output[offset + index] += right_buffer[index];
            }
        }
    }

    fn update_params(
        &mut self,
        noise_mix: f32,
        noise_freq: f32,
        adsr: [f32; 4],
        rev_param: [f32; 5],
    ) {
        //update adsr
        self.plugin_data.adsr[0].set(adsr[0]);
        self.plugin_data.adsr[1].set(adsr[1]);
        self.plugin_data.adsr[2].set(adsr[2]);
        self.plugin_data.adsr[3].set(adsr[3]);

        self.plugin_data.noise_mix.set(noise_mix);
        self.plugin_data.noise_freq.set(noise_freq);

        self.plugin_data.rev_param[0].set(rev_param[0]);
        self.plugin_data.rev_param[1].set(rev_param[1]);
        self.plugin_data.rev_param[2].set(rev_param[2]);
        self.plugin_data.rev_param[3].set(rev_param[3]);
        self.plugin_data.rev_param[4].set(rev_param[4]);

        let gap = 48000.0 / noise_freq;
        let remainder = self.timestamp % gap as i64;
        self.timestamp += 1;
        if remainder == 0 {
            let nextf32 = self.plugin_data.rand.1.f32();
            self.plugin_data.rand.0.set(nextf32);
        }
    }
}

lv2_descriptors!({{cookiecutter.project_name}});
