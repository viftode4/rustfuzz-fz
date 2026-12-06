#![no_main]
use libfuzzer_sys::fuzz_target;
use base64::{Engine,engine::general_purpose::*};
fuzz_target!(|d:&[u8]|{ for e in [&STANDARD,&URL_SAFE,&STANDARD_NO_PAD,&URL_SAFE_NO_PAD]{ let s=e.encode(d); assert_eq!(e.decode(&s).unwrap(),d); let _=e.decode(d); } });
