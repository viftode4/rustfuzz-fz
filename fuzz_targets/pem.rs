#![no_main]
use libfuzzer_sys::fuzz_target;
fuzz_target!(|d:&[u8]|{ let mut r=d; for i in rustls_pemfile::read_all(&mut r){ let _=i; } let mut r=d; let _:Vec<_>=rustls_pemfile::certs(&mut r).collect(); });
