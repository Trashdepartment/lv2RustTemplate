use dsp::Voice;
use fundsp::numeric_array::NumericArray;
<<<<<<< Updated upstream
// Use the pr`lude and the `wmidi` crate.
use fundsp::prelude::*;
use lv2::lv2_atom::sequence::SequenceIterator;
=======
// Use the prelude and the `wmidi` crate.
>>>>>>> Stashed changes
use lv2::prelude::Map;
use lv2::prelude::*;

use std::array;
use std::convert::TryInto;
use wmidi::*;
mod arp;

#[derive(PortCollection)]
pub struct Ports {
    midi: InputPort<AtomPort>,
    left_output: OutputPort<Audio>,
    right_output: OutputPort<Audio>,
    attack: InputPort<Control>,
    crushsteps: InputPort<Control>,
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
pub struct {{cookiecutter.plugin_name}} {
    active_voices: [bool; 128],
    notes: [Shared; 128],
    program: u8,
    urids: URIDs,
    voices: [Voice; 128], //Yes it is an AudioNode
}



impl {{cookiecutter.plugin_name}} {
    // A function to write a chunk of output, to be called from `run()`. If the gate
    // is high, then the input will be passed through for this chunk, otherwise
    // silence is written.
    fn on_note(&mut self, midi: usize) {
        if !self.active_voices[midi] {
            self.active_voices[midi] = true;
        }
        self.notes[midi].set(1.0);
    }
    fn off_note(&mut self, midi: u8) {
        self.notes[midi as usize].set(-1.0);
    }
    fn init_voices(&mut self, sample_rate: f64) {
        let array: [Voice; 128] =
            array::from_fn(|i| dsp::create_voice(i as u8, &self.notes[i], sample_rate));
        self.voices = array;
    }
    fn tick(&mut self, left_frame: &mut f32, right_frame: &mut f32, crushsteps: u8) {
        let mut out_tick: NumericArray<f32, U2> = [0.0; 2].into();
        for i in 0..128 {
            match self.active_voices[i] {
                true => {
                    let voice = &mut self.voices[i];
                    let output = voice.tick(&Frame::from([]));
                    out_tick[0] += output[0];
                    out_tick[1] += output[1];
                }
                _ => continue,
            }
        }

    }

    fn process(
        &mut self,
        count: usize,
        offset: usize,
        crushsteps: u8,
        left_output: &mut [f32],
        right_output: &mut [f32],
    ) {
        let mut left_buffer: Vec<f32>;
        let mut right_buffer: Vec<f32>;
        let mut empty = [F32x::new([0.0; 8]); 64];
        let mut out_buffer = BufferMut::new(&mut empty);

        for i in 0..128 {
            match self.active_voices[i] {
                true => {
                    let voice = &mut self.voices[i];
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
                _ => continue,
            }
            for index in 0..left_buffer.len() {
                left_output[offset + index] += left_buffer[index];
            }
            for index in 0..right_buffer.len() {
                right_output[offset + index] += right_buffer[index];
            }
        }
    }
}

impl Plugin for {{cookiecutter.plugin_name}} {
    type AudioFeatures = ();
    type InitFeatures = Features<'static>;
    type Ports = Ports;

    fn new(plugin_info: &PluginInfo, features: &mut Features<'static>) -> Option<Self> {
        let notes = array::from_fn(|_i| shared(-1.0));
        let mut result = Self {
            active_voices: [false; 128],
            notes,
            program: 0,
            urids: features.map.populate_collection()?,
            voices: array::from_fn(|_| dsp::create_default(plugin_info.sample_rate())),
        };
        result.init_voices(plugin_info.sample_rate());

        Some(result)
    }

    //fuck my life im sorry bruh
    fn run<'a>(&mut self, ports: &mut Ports, _: &mut (), _: u32) {
        let mut offset: usize = 0;
        let bufsize = ports.left_output.len();
        let buf_repeat_count = bufsize / 64;
        //imma just assume that buffer is mult of 64, fuck it

        let mut midi_sequence = ports
            .midi
            .read(self.urids.atom.sequence, self.urids.unit.beat)
            .unwrap();

        for i in 0..buf_repeat_count {
            for count in 0..64 {
                let message = match midi_sequence.next() {
                    Some((t, m)) => m.read(self.urids.midi.wmidi, ()),
                    _ => None,
                };
                if let Some(msg) = message {
                    match msg {
                        MidiMessage::NoteOn(_, n, _) => self.on_note(n as usize),
                        MidiMessage::NoteOff(_, n, _) => self.off_note(n.into()),
                        _ => {}
                    }
                } else {
                    continue;
                }
            } //todo
              //todo
              //
            let crushsteps = *ports.crushsteps;
            self.process(
                64,
                offset,
                crushsteps as u8,
                &mut ports.left_output,
                &mut ports.right_output,
            );
            offset += 64;
        }

        // During it's runtime, the host might decide to deactivate the plugin. When the
        // plugin is reactivated, the host calls this method which gives the plugin an
        // opportunity to reset it's internal state.
    }
    fn activate(&mut self, _features: &mut Features<'static>) {}
}

lv2_descriptors!({{cookiecutter.plugin_name}});
