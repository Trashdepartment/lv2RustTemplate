use crate::utils::*;
use fundsp::hacker::*;

pub fn create_voice(
    midi: u8,
    input: &Shared,
    sample_rate: f64,
    noise_mix: &Shared,
    rand: &Shared,
    rev_params: &[Shared; 5],
    adsr: &[Shared; 4],
) -> Voice {
    let [attack, decay, sustain, release] = [
        adsr[0].value(),
        adsr[1].value(),
        adsr[2].value(),
        adsr[3].value(),
    ];
    let midifreq = midi_hz(midi as f32);
    let noise_freq = (var(rand) - constant(0.5)) * var(noise_mix) * constant(midifreq);
    let my_synth = (noise_freq + constant(midifreq)) >> rossler();
    let reverb = (pass() ^ pass())
        >> reverb2_stereo(
            rev_params[0].value(),
            rev_params[1].value(),
            rev_params[2].value(),
            rev_params[3].value(),
            lowpole_hz(rev_params[4].value()),
        );
    let mut adsr = var(input) >> adsr_live(attack, decay, sustain, release) >> pass();
    let mut an_voice = adsr >> ((pass() * my_synth >> reverb) ^ pass());
    let mut type_erased = unit::<U0, U3>(Box::new(an_voice));
    type_erased.set_sample_rate(sample_rate);
    type_erased.allocate();
    Voice(type_erased)
}

pub fn create_default(sample_rate: f64) -> Voice {
    let mut default = constant(0.0) >> (pass() ^ pass() ^ pass());
    let mut type_erased = unit::<U0, U3>(Box::new(default));
    type_erased.set_sample_rate(sample_rate);
    Voice(type_erased)
}
