#![no_main]
use libfuzzer_sys::fuzz_target;
use hickory_proto::op::Message;
// decode -> encode -> decode must be stable
fuzz_target!(|d:&[u8]|{
 if let Ok(m)=Message::from_vec(d){
  if let Ok(b)=m.to_vec(){
   let m2=Message::from_vec(&b).expect("re-encoded message fails to decode");
   assert_eq!(m.queries(),m2.queries());
   assert_eq!(m.answers().len(),m2.answers().len());
  }
 }
});
