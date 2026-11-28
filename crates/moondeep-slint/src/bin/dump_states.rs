//! dump_states — proof-harness driver for the Descent
//! playback lane: prints the performed frame state (the
//! proof compositor's JSON) for (girl, clip, frame) triples.
//!
//! Usage: dump_states <girl> <clip> <frame> [<frame> ...]
//! Frames are clip frames at the clip's key rate. Output is
//! one JSON object per line. This binary is evidence tooling
//! for the expected-vs-seen proof; it performs no I/O beyond
//! stdout and loads only the admitted library.

use moondeep_slint::playback::library;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 4 {
        eprintln!("usage: dump_states <girl> <clip> <frame> [<frame> ...]");
        std::process::exit(2);
    }
    let lib = library();
    let clip = lib
        .clip(&args[1], &args[2])
        .unwrap_or_else(|| panic!("no admitted clip {}/{}", args[1], args[2]));
    for arg in &args[3..] {
        let frame: f32 = arg.parse().expect("frame is a number");
        let state = lib
            .perform(&args[1], &args[2], frame / clip.rate_fps)
            .expect("performs");
        println!("{}", state.to_json());
    }
}
