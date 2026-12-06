fn main(){
 for s in ["27777777777777777777","27777777777777777777\n","27777777777777777777 ","27777777777777777777\r","27777777777777777777\r\r\n\n\n\n","18446744073709551616","18446744073709551616\n","18446744073709551615\n","[27777777777777777777]","[27777777777777777777\n]","1e400","1e400\n","-27777777777777777777\n","123456789012345678901234567890\n","12345678901234567890123\n"]{
  let mut b=s.as_bytes().to_vec();
  let a=serde_json::from_slice::<serde_json::Value>(s.as_bytes());
  let r=simd_json::serde::from_slice::<serde_json::Value>(&mut b);
  println!("{:?} serde={:?} simd={:?}",s,a.as_ref().map_err(|e|e.to_string()),r.as_ref().map_err(|e|e.to_string()));
 }
}
