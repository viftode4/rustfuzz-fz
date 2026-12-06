#![no_main]
use libfuzzer_sys::fuzz_target;
fuzz_target!(|d:&[u8]|{ if let Ok(s)=std::str::from_utf8(d){ use time::format_description::well_known::*; let _=time::OffsetDateTime::parse(s,&Rfc3339); let _=time::OffsetDateTime::parse(s,&Rfc2822); let _=time::OffsetDateTime::parse(s,&Iso8601::DEFAULT); let _=time::Date::parse(s,&Iso8601::DEFAULT); let _=time::format_description::parse(s); let _=time::Duration::try_from(std::time::Duration::from_secs(d.len() as u64)); } });
