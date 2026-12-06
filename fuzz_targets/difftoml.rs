#![no_main]
use libfuzzer_sys::fuzz_target;
fuzz_target!(|d:&[u8]|{ if let Ok(s)=std::str::from_utf8(d){
 let a=s.parse::<toml::Table>().is_ok();
 let b=s.parse::<toml_edit::DocumentMut>().is_ok();
 if a!=b { panic!("accept mismatch toml={} toml_edit={} {:?}",a,b,s); }
}});
