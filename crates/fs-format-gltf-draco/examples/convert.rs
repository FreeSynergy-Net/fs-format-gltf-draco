//! Pattern: Facade (example) – `convert <in.glb> <out.glb>`: the one conversion of the package from a shell, for a look at a file.
use fs_format_gltf_draco::{Limits, measure, to_plain_gltf};

fn main() {
    let mut args = std::env::args().skip(1);
    let (Some(input), Some(output)) = (args.next(), args.next()) else {
        eprintln!("usage: convert <in.glb> <out.glb>");
        std::process::exit(2);
    };
    let bytes = std::fs::read(&input).expect("the input reads");
    println!(
        "requires: {:?}",
        measure(&bytes, &Limits::default()).map(|m| m.required)
    );
    match to_plain_gltf(&bytes, &Limits::default()) {
        Ok(plain) => {
            std::fs::write(&output, &plain).expect("the output writes");
            println!("{} bytes in, {} bytes out", bytes.len(), plain.len());
        }
        Err(e) => {
            eprintln!("refused: {e}");
            std::process::exit(1);
        }
    }
}
