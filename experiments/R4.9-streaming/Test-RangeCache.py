"""Build the range cache and run its tests directly from the R4.9 patch."""
import argparse
from pathlib import Path
import shutil
import subprocess
import tempfile

MODULES = [f"crates/victory-hle/src/modules/dstorage/{name}.rs" for name in ("ranges", "resident")]
PATCH = Path(__file__).resolve().with_name("Vice-Knights-R49-resident.patch")
MANIFEST = """[package]
name = "vice-knights-range-cache-check"
version = "0.1.0"
edition = "2024"
rust-version = "1.89"

[lib]
path = "lib.rs"

[dependencies]
tracing = { version = "=0.1.44", default-features = false, features = ["std"] }
"""
LIB = '''#[cfg(test)]
#[path = "crates/victory-hle/src/modules/dstorage/ranges.rs"]
mod ranges;

#[cfg(test)]
#[path = "crates/victory-hle/src/modules/dstorage/resident.rs"]
mod resident;

#[cfg(test)]
mod public_checks {
    use super::ranges::{cache, new_open, Key};

    #[test]
    fn workers_can_read_the_same_completed_range() {
        let key = Key::new(new_open(), 8192, 4).unwrap();
        std::thread::scope(|workers| {
            for _ in 0..6 {
                workers.spawn(move || {
                    cache().insert(key, b"city");
                    assert_eq!(&*cache().get(key).unwrap(), b"city");
                });
            }
        });
    }
}
'''


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--offline", action="store_true", help="Use locally cached Cargo dependencies")
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix="vice-knights-range-check-") as temp:
        project = Path(temp)
        subprocess.run(["git", "apply", *("--include=" + module for module in MODULES), str(PATCH)], cwd=project, check=True)
        if not all((project / module).is_file() for module in MODULES):
            raise RuntimeError("Range cache module missing from patch")
        (project / "Cargo.toml").write_text(MANIFEST, encoding="utf-8")
        (project / "lib.rs").write_text(LIB, encoding="utf-8")
        shutil.copyfile(PATCH.with_name("RangeCache.Cargo.lock"), project/"Cargo.lock")
        command = ["cargo", "test", "--locked", "--lib", "-j", "1"]
        if args.offline:
            command.append("--offline")
        subprocess.run(command, cwd=project, check=True)


if __name__ == "__main__":
    main()
