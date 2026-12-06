#![no_main]
use libfuzzer_sys::fuzz_target;
fuzz_target!(|d:&[u8]|{ let mut dec=fluke_hpack::Decoder::new(); let _=dec.decode(d); });
