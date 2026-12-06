#![no_main]
use libfuzzer_sys::fuzz_target;
fuzz_target!(|d:&[u8]|{ let mut r=csv::ReaderBuilder::new().flexible(true).from_reader(d); for x in r.records(){ if x.is_err(){break;} } });
