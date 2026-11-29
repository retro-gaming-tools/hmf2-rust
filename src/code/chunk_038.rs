#![allow(warnings)]
use recomp_runtime::Cpu;
use super::*;

pub fn f_110ef170(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef170); }
 let mut pc: u32 = 0x110ef170;
 loop { match pc {
 0x110ef170 => {
  { let v = 0x11182920u32; cpu.push(v); }
  { let v = 0x1117170cu32; cpu.push(v); }
  { let v = 0x1116b004u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11182914u32; cpu.push(v); }
  { let v: u32 = 0x112c5980u32; cpu.ecx = v; }
  cpu.push(0x110ef190); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef1b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef1b0); }
 let mut pc: u32 = 0x110ef1b0;
 loop { match pc {
 0x110ef1b0 => {
  { let v: u32 = 0x112c5980u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef1c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef1c0); }
 let mut pc: u32 = 0x110ef1c0;
 loop { match pc {
 0x110ef1c0 => {
  cpu.push(0x110ef1c5); f_110ef1d0(cpu);
  pc = 0x110ef200; continue;
 }
 0x110ef200 => {
  { let v = 0x110ef210u32; cpu.push(v); }
  cpu.push(0x110ef20a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef1d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef1d0); }
 let mut pc: u32 = 0x110ef1d0;
 loop { match pc {
 0x110ef1d0 => {
  { let v = 0x1118294cu32; cpu.push(v); }
  { let v = 0x1118288cu32; cpu.push(v); }
  { let v = 0x11182888u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1118293cu32; cpu.push(v); }
  { let v: u32 = 0x112c6550u32; cpu.ecx = v; }
  cpu.push(0x110ef1f0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef210(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef210); }
 let mut pc: u32 = 0x110ef210;
 loop { match pc {
 0x110ef210 => {
  { let v: u32 = 0x112c6550u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef220(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef220); }
 let mut pc: u32 = 0x110ef220;
 loop { match pc {
 0x110ef220 => {
  cpu.push(0x110ef225); f_110ef230(cpu);
  pc = 0x110ef260; continue;
 }
 0x110ef260 => {
  { let v = 0x110ef270u32; cpu.push(v); }
  cpu.push(0x110ef26a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef230(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef230); }
 let mut pc: u32 = 0x110ef230;
 loop { match pc {
 0x110ef230 => {
  { let v = 0x11182980u32; cpu.push(v); }
  { let v = 0x1117170cu32; cpu.push(v); }
  { let v = 0x1116b004u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11182974u32; cpu.push(v); }
  { let v: u32 = 0x112c65a0u32; cpu.ecx = v; }
  cpu.push(0x110ef250); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef270(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef270); }
 let mut pc: u32 = 0x110ef270;
 loop { match pc {
 0x110ef270 => {
  { let v: u32 = 0x112c65a0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef280(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef280); }
 let mut pc: u32 = 0x110ef280;
 loop { match pc {
 0x110ef280 => {
  cpu.push(0x110ef285); f_110ef290(cpu);
  pc = 0x110ef2c0; continue;
 }
 0x110ef2c0 => {
  { let v = 0x110ef2d0u32; cpu.push(v); }
  cpu.push(0x110ef2ca); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef290(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef290); }
 let mut pc: u32 = 0x110ef290;
 loop { match pc {
 0x110ef290 => {
  { let v = 0x111829b8u32; cpu.push(v); }
  { let v = 0x1117170cu32; cpu.push(v); }
  { let v = 0x1116b004u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x111829acu32; cpu.push(v); }
  { let v: u32 = 0x112c54a0u32; cpu.ecx = v; }
  cpu.push(0x110ef2b0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef2d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef2d0); }
 let mut pc: u32 = 0x110ef2d0;
 loop { match pc {
 0x110ef2d0 => {
  { let v: u32 = 0x112c54a0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef2e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef2e0); }
 let mut pc: u32 = 0x110ef2e0;
 loop { match pc {
 0x110ef2e0 => {
  cpu.push(0x110ef2e5); f_110ef2f0(cpu);
  pc = 0x110ef320; continue;
 }
 0x110ef320 => {
  { let v = 0x110ef330u32; cpu.push(v); }
  cpu.push(0x110ef32a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef2f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef2f0); }
 let mut pc: u32 = 0x110ef2f0;
 loop { match pc {
 0x110ef2f0 => {
  { let v = 0x111829f0u32; cpu.push(v); }
  { let v = 0x1117170cu32; cpu.push(v); }
  { let v = 0x1116b004u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x111829e4u32; cpu.push(v); }
  { let v: u32 = 0x112c5a20u32; cpu.ecx = v; }
  cpu.push(0x110ef310); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef330(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef330); }
 let mut pc: u32 = 0x110ef330;
 loop { match pc {
 0x110ef330 => {
  { let v: u32 = 0x112c5a20u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef340(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef340); }
 let mut pc: u32 = 0x110ef340;
 loop { match pc {
 0x110ef340 => {
  cpu.push(0x110ef345); f_110ef350(cpu);
  pc = 0x110ef380; continue;
 }
 0x110ef380 => {
  { let v = 0x110ef390u32; cpu.push(v); }
  cpu.push(0x110ef38a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef350(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef350); }
 let mut pc: u32 = 0x110ef350;
 loop { match pc {
 0x110ef350 => {
  { let v = 0x11182a2cu32; cpu.push(v); }
  { let v = 0x1118288cu32; cpu.push(v); }
  { let v = 0x11182888u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11182a1cu32; cpu.push(v); }
  { let v: u32 = 0x112c6410u32; cpu.ecx = v; }
  cpu.push(0x110ef370); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef390(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef390); }
 let mut pc: u32 = 0x110ef390;
 loop { match pc {
 0x110ef390 => {
  { let v: u32 = 0x112c6410u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef3a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef3a0); }
 let mut pc: u32 = 0x110ef3a0;
 loop { match pc {
 0x110ef3a0 => {
  cpu.push(0x110ef3a5); f_110ef3b0(cpu);
  pc = 0x110ef3e0; continue;
 }
 0x110ef3e0 => {
  { let v = 0x110ef3f0u32; cpu.push(v); }
  cpu.push(0x110ef3ea); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef3b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef3b0); }
 let mut pc: u32 = 0x110ef3b0;
 loop { match pc {
 0x110ef3b0 => {
  { let v = 0x11182a70u32; cpu.push(v); }
  { let v = 0x1117170cu32; cpu.push(v); }
  { let v = 0x1116b004u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11182a64u32; cpu.push(v); }
  { let v: u32 = 0x112c5be0u32; cpu.ecx = v; }
  cpu.push(0x110ef3d0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef3f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef3f0); }
 let mut pc: u32 = 0x110ef3f0;
 loop { match pc {
 0x110ef3f0 => {
  { let v: u32 = 0x112c5be0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef400(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef400); }
 let mut pc: u32 = 0x110ef400;
 loop { match pc {
 0x110ef400 => {
  cpu.push(0x110ef405); f_110ef410(cpu);
  pc = 0x110ef440; continue;
 }
 0x110ef440 => {
  { let v = 0x110ef450u32; cpu.push(v); }
  cpu.push(0x110ef44a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef410(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef410); }
 let mut pc: u32 = 0x110ef410;
 loop { match pc {
 0x110ef410 => {
  { let v = 0x11182aa8u32; cpu.push(v); }
  { let v = 0x1117170cu32; cpu.push(v); }
  { let v = 0x1116b004u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11182a9cu32; cpu.push(v); }
  { let v: u32 = 0x112c5cb0u32; cpu.ecx = v; }
  cpu.push(0x110ef430); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef450(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef450); }
 let mut pc: u32 = 0x110ef450;
 loop { match pc {
 0x110ef450 => {
  { let v: u32 = 0x112c5cb0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef460(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef460); }
 let mut pc: u32 = 0x110ef460;
 loop { match pc {
 0x110ef460 => {
  cpu.push(0x110ef465); f_110ef470(cpu);
  pc = 0x110ef4a0; continue;
 }
 0x110ef4a0 => {
  { let v = 0x110ef4b0u32; cpu.push(v); }
  cpu.push(0x110ef4aa); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef470(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef470); }
 let mut pc: u32 = 0x110ef470;
 loop { match pc {
 0x110ef470 => {
  { let v = 0x11182ae0u32; cpu.push(v); }
  { let v = 0x1117170cu32; cpu.push(v); }
  { let v = 0x1116b004u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11182ad4u32; cpu.push(v); }
  { let v: u32 = 0x112c5d00u32; cpu.ecx = v; }
  cpu.push(0x110ef490); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef4b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef4b0); }
 let mut pc: u32 = 0x110ef4b0;
 loop { match pc {
 0x110ef4b0 => {
  { let v: u32 = 0x112c5d00u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef4c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef4c0); }
 let mut pc: u32 = 0x110ef4c0;
 loop { match pc {
 0x110ef4c0 => {
  cpu.push(0x110ef4c5); f_110ef4d0(cpu);
  pc = 0x110ef500; continue;
 }
 0x110ef500 => {
  { let v = 0x110ef510u32; cpu.push(v); }
  cpu.push(0x110ef50a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef4d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef4d0); }
 let mut pc: u32 = 0x110ef4d0;
 loop { match pc {
 0x110ef4d0 => {
  { let v = 0x11182b1cu32; cpu.push(v); }
  { let v = 0x1118288cu32; cpu.push(v); }
  { let v = 0x11182888u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11182b0cu32; cpu.push(v); }
  { let v: u32 = 0x112c5c30u32; cpu.ecx = v; }
  cpu.push(0x110ef4f0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef510(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef510); }
 let mut pc: u32 = 0x110ef510;
 loop { match pc {
 0x110ef510 => {
  { let v: u32 = 0x112c5c30u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef520(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef520); }
 let mut pc: u32 = 0x110ef520;
 loop { match pc {
 0x110ef520 => {
  cpu.push(0x110ef525); f_110ef530(cpu);
  pc = 0x110ef560; continue;
 }
 0x110ef560 => {
  { let v = 0x110ef570u32; cpu.push(v); }
  cpu.push(0x110ef56a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef530(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef530); }
 let mut pc: u32 = 0x110ef530;
 loop { match pc {
 0x110ef530 => {
  { let v = 0x11182b68u32; cpu.push(v); }
  { let v = 0x11182b5cu32; cpu.push(v); }
  { let v = 0x1116b004u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11182b54u32; cpu.push(v); }
  { let v: u32 = 0x112c57f0u32; cpu.ecx = v; }
  cpu.push(0x110ef550); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef570(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef570); }
 let mut pc: u32 = 0x110ef570;
 loop { match pc {
 0x110ef570 => {
  { let v: u32 = 0x112c57f0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef580(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef580); }
 let mut pc: u32 = 0x110ef580;
 loop { match pc {
 0x110ef580 => {
  cpu.push(0x110ef585); f_110ef590(cpu);
  pc = 0x110ef5c0; continue;
 }
 0x110ef5c0 => {
  { let v = 0x110ef5d0u32; cpu.push(v); }
  cpu.push(0x110ef5ca); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef590(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef590); }
 let mut pc: u32 = 0x110ef590;
 loop { match pc {
 0x110ef590 => {
  { let v = 0x11182bacu32; cpu.push(v); }
  { let v = 0x11182b5cu32; cpu.push(v); }
  { let v = 0x1116b004u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11182ba4u32; cpu.push(v); }
  { let v: u32 = 0x112c5840u32; cpu.ecx = v; }
  cpu.push(0x110ef5b0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef5d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef5d0); }
 let mut pc: u32 = 0x110ef5d0;
 loop { match pc {
 0x110ef5d0 => {
  { let v: u32 = 0x112c5840u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef5e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef5e0); }
 let mut pc: u32 = 0x110ef5e0;
 loop { match pc {
 0x110ef5e0 => {
  cpu.push(0x110ef5e5); f_110ef5f0(cpu);
  pc = 0x110ef620; continue;
 }
 0x110ef620 => {
  { let v = 0x110ef630u32; cpu.push(v); }
  cpu.push(0x110ef62a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef5f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef5f0); }
 let mut pc: u32 = 0x110ef5f0;
 loop { match pc {
 0x110ef5f0 => {
  { let v = 0x11182bf0u32; cpu.push(v); }
  { let v = 0x11182b5cu32; cpu.push(v); }
  { let v = 0x1116b004u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11182be8u32; cpu.push(v); }
  { let v: u32 = 0x112c57a0u32; cpu.ecx = v; }
  cpu.push(0x110ef610); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef630(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef630); }
 let mut pc: u32 = 0x110ef630;
 loop { match pc {
 0x110ef630 => {
  { let v: u32 = 0x112c57a0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef640(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef640); }
 let mut pc: u32 = 0x110ef640;
 loop { match pc {
 0x110ef640 => {
  cpu.push(0x110ef645); f_110ef650(cpu);
  pc = 0x110ef680; continue;
 }
 0x110ef680 => {
  { let v = 0x110ef690u32; cpu.push(v); }
  cpu.push(0x110ef68a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef650(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef650); }
 let mut pc: u32 = 0x110ef650;
 loop { match pc {
 0x110ef650 => {
  { let v = 0x11182c48u32; cpu.push(v); }
  { let v = 0x11182c38u32; cpu.push(v); }
  { let v = 0x11182888u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11182c2cu32; cpu.push(v); }
  { let v: u32 = 0x112c5f30u32; cpu.ecx = v; }
  cpu.push(0x110ef670); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef690(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef690); }
 let mut pc: u32 = 0x110ef690;
 loop { match pc {
 0x110ef690 => {
  { let v: u32 = 0x112c5f30u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef6a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef6a0); }
 let mut pc: u32 = 0x110ef6a0;
 loop { match pc {
 0x110ef6a0 => {
  cpu.push(0x110ef6a5); f_110ef6b0(cpu);
  pc = 0x110ef6e0; continue;
 }
 0x110ef6e0 => {
  { let v = 0x110ef6f0u32; cpu.push(v); }
  cpu.push(0x110ef6ea); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef6b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef6b0); }
 let mut pc: u32 = 0x110ef6b0;
 loop { match pc {
 0x110ef6b0 => {
  { let v = 0x11182c9cu32; cpu.push(v); }
  { let v = 0x1116b63cu32; cpu.push(v); }
  { let v = 0x1116bad4u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11182c8cu32; cpu.push(v); }
  { let v: u32 = 0x112c53b0u32; cpu.ecx = v; }
  cpu.push(0x110ef6d0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef6f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef6f0); }
 let mut pc: u32 = 0x110ef6f0;
 loop { match pc {
 0x110ef6f0 => {
  { let v: u32 = 0x112c53b0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef700(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef700); }
 let mut pc: u32 = 0x110ef700;
 loop { match pc {
 0x110ef700 => {
  cpu.push(0x110ef705); f_110ef710(cpu);
  pc = 0x110ef740; continue;
 }
 0x110ef740 => {
  { let v = 0x110ef750u32; cpu.push(v); }
  cpu.push(0x110ef74a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef710(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef710); }
 let mut pc: u32 = 0x110ef710;
 loop { match pc {
 0x110ef710 => {
  { let v = 0x11182cd0u32; cpu.push(v); }
  { let v = 0x1116b63cu32; cpu.push(v); }
  { let v = 0x1116bad4u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11182cc4u32; cpu.push(v); }
  { let v: u32 = 0x112c5ee0u32; cpu.ecx = v; }
  cpu.push(0x110ef730); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef750(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef750); }
 let mut pc: u32 = 0x110ef750;
 loop { match pc {
 0x110ef750 => {
  { let v: u32 = 0x112c5ee0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef760(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef760); }
 let mut pc: u32 = 0x110ef760;
 loop { match pc {
 0x110ef760 => {
  cpu.push(0x110ef765); f_110ef770(cpu);
  pc = 0x110ef7a0; continue;
 }
 0x110ef7a0 => {
  { let v = 0x110ef7b0u32; cpu.push(v); }
  cpu.push(0x110ef7aa); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef770(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef770); }
 let mut pc: u32 = 0x110ef770;
 loop { match pc {
 0x110ef770 => {
  { let v = 0x11182d04u32; cpu.push(v); }
  { let v = 0x1116b63cu32; cpu.push(v); }
  { let v = 0x1116bad4u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11182cf8u32; cpu.push(v); }
  { let v: u32 = 0x112c5fd0u32; cpu.ecx = v; }
  cpu.push(0x110ef790); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef7b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef7b0); }
 let mut pc: u32 = 0x110ef7b0;
 loop { match pc {
 0x110ef7b0 => {
  { let v: u32 = 0x112c5fd0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef7c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef7c0); }
 let mut pc: u32 = 0x110ef7c0;
 loop { match pc {
 0x110ef7c0 => {
  cpu.push(0x110ef7c5); f_110ef7d0(cpu);
  pc = 0x110ef800; continue;
 }
 0x110ef800 => {
  { let v = 0x110ef810u32; cpu.push(v); }
  cpu.push(0x110ef80a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef7d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef7d0); }
 let mut pc: u32 = 0x110ef7d0;
 loop { match pc {
 0x110ef7d0 => {
  { let v = 0x11182d30u32; cpu.push(v); }
  { let v = 0x1116b390u32; cpu.push(v); }
  { let v = 0x1116b27cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11182d28u32; cpu.push(v); }
  { let v: u32 = 0x112c62d0u32; cpu.ecx = v; }
  cpu.push(0x110ef7f0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef810(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef810); }
 let mut pc: u32 = 0x110ef810;
 loop { match pc {
 0x110ef810 => {
  { let v: u32 = 0x112c62d0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef820(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef820); }
 let mut pc: u32 = 0x110ef820;
 loop { match pc {
 0x110ef820 => {
  cpu.push(0x110ef825); f_110ef830(cpu);
  pc = 0x110ef850; continue;
 }
 0x110ef850 => {
  { let v = 0x110ef860u32; cpu.push(v); }
  cpu.push(0x110ef85a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef830(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef830); }
 let mut pc: u32 = 0x110ef830;
 loop { match pc {
 0x110ef830 => {
  { let v = 0x11182d78u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11182d70u32; cpu.push(v); }
  { let v: u32 = 0x112c5590u32; cpu.ecx = v; }
  cpu.push(0x110ef84a); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef860(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef860); }
 let mut pc: u32 = 0x110ef860;
 loop { match pc {
 0x110ef860 => {
  { let v: u32 = 0x112c5590u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef870(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef870); }
 let mut pc: u32 = 0x110ef870;
 loop { match pc {
 0x110ef870 => {
  cpu.push(0x110ef875); f_110ef880(cpu);
  pc = 0x110ef8b0; continue;
 }
 0x110ef8b0 => {
  { let v = 0x110ef8c0u32; cpu.push(v); }
  cpu.push(0x110ef8ba); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef880(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef880); }
 let mut pc: u32 = 0x110ef880;
 loop { match pc {
 0x110ef880 => {
  { let v = 0x11182d9cu32; cpu.push(v); }
  { let v = 0x1116b390u32; cpu.push(v); }
  { let v = 0x1116b27cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11182d94u32; cpu.push(v); }
  { let v: u32 = 0x112c5e40u32; cpu.ecx = v; }
  cpu.push(0x110ef8a0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef8c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef8c0); }
 let mut pc: u32 = 0x110ef8c0;
 loop { match pc {
 0x110ef8c0 => {
  { let v: u32 = 0x112c5e40u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef8d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef8d0); }
 let mut pc: u32 = 0x110ef8d0;
 loop { match pc {
 0x110ef8d0 => {
  cpu.push(0x110ef8d5); f_110ef8e0(cpu);
  pc = 0x110ef900; continue;
 }
 0x110ef900 => {
  { let v = 0x110ef910u32; cpu.push(v); }
  cpu.push(0x110ef90a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef8e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef8e0); }
 let mut pc: u32 = 0x110ef8e0;
 loop { match pc {
 0x110ef8e0 => {
  { let v = 0x11182de0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11182dd8u32; cpu.push(v); }
  { let v: u32 = 0x112c5890u32; cpu.ecx = v; }
  cpu.push(0x110ef8fa); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef910(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef910); }
 let mut pc: u32 = 0x110ef910;
 loop { match pc {
 0x110ef910 => {
  { let v: u32 = 0x112c5890u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef920(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef920); }
 let mut pc: u32 = 0x110ef920;
 loop { match pc {
 0x110ef920 => {
  cpu.push(0x110ef925); f_110ef930(cpu);
  pc = 0x110ef960; continue;
 }
 0x110ef960 => {
  { let v = 0x110ef970u32; cpu.push(v); }
  cpu.push(0x110ef96a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef930(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef930); }
 let mut pc: u32 = 0x110ef930;
 loop { match pc {
 0x110ef930 => {
  { let v = 0x11182e04u32; cpu.push(v); }
  { let v = 0x1116b390u32; cpu.push(v); }
  { let v = 0x1116b27cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11182dfcu32; cpu.push(v); }
  { let v: u32 = 0x112c6460u32; cpu.ecx = v; }
  cpu.push(0x110ef950); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef970(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef970); }
 let mut pc: u32 = 0x110ef970;
 loop { match pc {
 0x110ef970 => {
  { let v: u32 = 0x112c6460u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef980(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef980); }
 let mut pc: u32 = 0x110ef980;
 loop { match pc {
 0x110ef980 => {
  cpu.push(0x110ef985); f_110ef990(cpu);
  pc = 0x110ef9b0; continue;
 }
 0x110ef9b0 => {
  { let v = 0x110ef9c0u32; cpu.push(v); }
  cpu.push(0x110ef9ba); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef990(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef990); }
 let mut pc: u32 = 0x110ef990;
 loop { match pc {
 0x110ef990 => {
  { let v = 0x11182e4cu32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11182e44u32; cpu.push(v); }
  { let v: u32 = 0x112c5660u32; cpu.ecx = v; }
  cpu.push(0x110ef9aa); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef9c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef9c0); }
 let mut pc: u32 = 0x110ef9c0;
 loop { match pc {
 0x110ef9c0 => {
  { let v: u32 = 0x112c5660u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef9d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef9d0); }
 let mut pc: u32 = 0x110ef9d0;
 loop { match pc {
 0x110ef9d0 => {
  cpu.push(0x110ef9d5); f_110ef9e0(cpu);
  pc = 0x110efa10; continue;
 }
 0x110efa10 => {
  { let v = 0x110efa20u32; cpu.push(v); }
  cpu.push(0x110efa1a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ef9e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ef9e0); }
 let mut pc: u32 = 0x110ef9e0;
 loop { match pc {
 0x110ef9e0 => {
  { let v = 0x11182e74u32; cpu.push(v); }
  { let v = 0x1116b390u32; cpu.push(v); }
  { let v = 0x1116b27cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11182e68u32; cpu.push(v); }
  { let v: u32 = 0x112c6070u32; cpu.ecx = v; }
  cpu.push(0x110efa00); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110efa20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110efa20); }
 let mut pc: u32 = 0x110efa20;
 loop { match pc {
 0x110efa20 => {
  { let v: u32 = 0x112c6070u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110efa30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110efa30); }
 let mut pc: u32 = 0x110efa30;
 loop { match pc {
 0x110efa30 => {
  cpu.push(0x110efa35); f_110efa40(cpu);
  pc = 0x110efa60; continue;
 }
 0x110efa60 => {
  { let v = 0x110efa70u32; cpu.push(v); }
  cpu.push(0x110efa6a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110efa40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110efa40); }
 let mut pc: u32 = 0x110efa40;
 loop { match pc {
 0x110efa40 => {
  { let v = 0x11182ec4u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11182eb8u32; cpu.push(v); }
  { let v: u32 = 0x112c5af0u32; cpu.ecx = v; }
  cpu.push(0x110efa5a); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110efa70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110efa70); }
 let mut pc: u32 = 0x110efa70;
 loop { match pc {
 0x110efa70 => {
  { let v: u32 = 0x112c5af0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110efa80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110efa80); }
 let mut pc: u32 = 0x110efa80;
 loop { match pc {
 0x110efa80 => {
  cpu.push(0x110efa85); f_110efa90(cpu);
  pc = 0x110efac0; continue;
 }
 0x110efac0 => {
  { let v = 0x110efad0u32; cpu.push(v); }
  cpu.push(0x110efaca); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110efa90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110efa90); }
 let mut pc: u32 = 0x110efa90;
 loop { match pc {
 0x110efa90 => {
  { let v = 0x11182ef0u32; cpu.push(v); }
  { let v = 0x1116b390u32; cpu.push(v); }
  { let v = 0x1116b27cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11182ee4u32; cpu.push(v); }
  { let v: u32 = 0x112c54f0u32; cpu.ecx = v; }
  cpu.push(0x110efab0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110efad0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110efad0); }
 let mut pc: u32 = 0x110efad0;
 loop { match pc {
 0x110efad0 => {
  { let v: u32 = 0x112c54f0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110efae0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110efae0); }
 let mut pc: u32 = 0x110efae0;
 loop { match pc {
 0x110efae0 => {
  cpu.push(0x110efae5); f_110efaf0(cpu);
  pc = 0x110efb10; continue;
 }
 0x110efb10 => {
  { let v = 0x110efb20u32; cpu.push(v); }
  cpu.push(0x110efb1a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110efaf0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110efaf0); }
 let mut pc: u32 = 0x110efaf0;
 loop { match pc {
 0x110efaf0 => {
  { let v = 0x11182f30u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11174a6cu32; cpu.push(v); }
  { let v: u32 = 0x112c61b0u32; cpu.ecx = v; }
  cpu.push(0x110efb0a); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110efb20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110efb20); }
 let mut pc: u32 = 0x110efb20;
 loop { match pc {
 0x110efb20 => {
  { let v: u32 = 0x112c61b0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110efb30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110efb30); }
 let mut pc: u32 = 0x110efb30;
 loop { match pc {
 0x110efb30 => {
  cpu.push(0x110efb35); f_110efb40(cpu);
  pc = 0x110efb70; continue;
 }
 0x110efb70 => {
  { let v = 0x110efb80u32; cpu.push(v); }
  cpu.push(0x110efb7a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110efb40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110efb40); }
 let mut pc: u32 = 0x110efb40;
 loop { match pc {
 0x110efb40 => {
  { let v = 0x1117b590u32; cpu.push(v); }
  { let v = 0x1116cdf4u32; cpu.push(v); }
  { let v = 0x1116c084u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11182f50u32; cpu.push(v); }
  { let v: u32 = 0x112c5aa0u32; cpu.ecx = v; }
  cpu.push(0x110efb60); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110efb80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110efb80); }
 let mut pc: u32 = 0x110efb80;
 loop { match pc {
 0x110efb80 => {
  { let v: u32 = 0x112c5aa0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110efb90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110efb90); }
 let mut pc: u32 = 0x110efb90;
 loop { match pc {
 0x110efb90 => {
  cpu.push(0x110efb95); f_110efba0(cpu);
  pc = 0x110efbd0; continue;
 }
 0x110efbd0 => {
  { let v = 0x110efbe0u32; cpu.push(v); }
  cpu.push(0x110efbda); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110efba0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110efba0); }
 let mut pc: u32 = 0x110efba0;
 loop { match pc {
 0x110efba0 => {
  { let v = 0x11182f7cu32; cpu.push(v); }
  { let v = 0x11182f6cu32; cpu.push(v); }
  { let v = 0x1116b27cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11182f5cu32; cpu.push(v); }
  { let v: u32 = 0x112c5da0u32; cpu.ecx = v; }
  cpu.push(0x110efbc0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110efbe0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110efbe0); }
 let mut pc: u32 = 0x110efbe0;
 loop { match pc {
 0x110efbe0 => {
  { let v: u32 = 0x112c5da0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110efbf0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110efbf0); }
 let mut pc: u32 = 0x110efbf0;
 loop { match pc {
 0x110efbf0 => {
  cpu.push(0x110efbf5); f_110efc00(cpu);
  pc = 0x110efc30; continue;
 }
 0x110efc30 => {
  { let v = 0x110efc40u32; cpu.push(v); }
  cpu.push(0x110efc3a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110efc00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110efc00); }
 let mut pc: u32 = 0x110efc00;
 loop { match pc {
 0x110efc00 => {
  { let v = 0x1117b590u32; cpu.push(v); }
  { let v = 0x1116cdf4u32; cpu.push(v); }
  { let v = 0x1116c084u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11173638u32; cpu.push(v); }
  { let v: u32 = 0x112c58e0u32; cpu.ecx = v; }
  cpu.push(0x110efc20); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110efc40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110efc40); }
 let mut pc: u32 = 0x110efc40;
 loop { match pc {
 0x110efc40 => {
  { let v: u32 = 0x112c58e0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110efc50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110efc50); }
 let mut pc: u32 = 0x110efc50;
 loop { match pc {
 0x110efc50 => {
  cpu.push(0x110efc55); f_110efc60(cpu);
  pc = 0x110efc90; continue;
 }
 0x110efc90 => {
  { let v = 0x110efca0u32; cpu.push(v); }
  cpu.push(0x110efc9a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110efc60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110efc60); }
 let mut pc: u32 = 0x110efc60;
 loop { match pc {
 0x110efc60 => {
  { let v = 0x11182fd4u32; cpu.push(v); }
  { let v = 0x11182fb0u32; cpu.push(v); }
  { let v = 0x11182fa8u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11182f9cu32; cpu.push(v); }
  { let v: u32 = 0x112c6280u32; cpu.ecx = v; }
  cpu.push(0x110efc80); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110efca0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110efca0); }
 let mut pc: u32 = 0x110efca0;
 loop { match pc {
 0x110efca0 => {
  { let v: u32 = 0x112c6280u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110efcb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110efcb0); }
 let mut pc: u32 = 0x110efcb0;
 loop { match pc {
 0x110efcb0 => {
  cpu.push(0x110efcb5); f_110efcc0(cpu);
  pc = 0x110efce0; continue;
 }
 0x110efce0 => {
  { let v = 0x110efcf0u32; cpu.push(v); }
  cpu.push(0x110efcea); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110efcc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110efcc0); }
 let mut pc: u32 = 0x110efcc0;
 loop { match pc {
 0x110efcc0 => {
  { let v = 0x11183078u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11183070u32; cpu.push(v); }
  { let v: u32 = 0x112c56b0u32; cpu.ecx = v; }
  cpu.push(0x110efcda); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110efcf0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110efcf0); }
 let mut pc: u32 = 0x110efcf0;
 loop { match pc {
 0x110efcf0 => {
  { let v: u32 = 0x112c56b0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110efd00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110efd00); }
 let mut pc: u32 = 0x110efd00;
 loop { match pc {
 0x110efd00 => {
  cpu.push(0x110efd05); f_110efd10(cpu);
  pc = 0x110efd30; continue;
 }
 0x110efd30 => {
  { let v = 0x110efd40u32; cpu.push(v); }
  cpu.push(0x110efd3a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110efd10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110efd10); }
 let mut pc: u32 = 0x110efd10;
 loop { match pc {
 0x110efd10 => {
  { let v = 0x111830a8u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11183090u32; cpu.push(v); }
  { let v: u32 = 0x112c5700u32; cpu.ecx = v; }
  cpu.push(0x110efd2a); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110efd40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110efd40); }
 let mut pc: u32 = 0x110efd40;
 loop { match pc {
 0x110efd40 => {
  { let v: u32 = 0x112c5700u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110efd50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110efd50); }
 let mut pc: u32 = 0x110efd50;
 loop { match pc {
 0x110efd50 => {
  cpu.push(0x110efd55); f_110efd60(cpu);
  pc = 0x110efd80; continue;
 }
 0x110efd80 => {
  { let v = 0x110efd90u32; cpu.push(v); }
  cpu.push(0x110efd8a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110efd60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110efd60); }
 let mut pc: u32 = 0x110efd60;
 loop { match pc {
 0x110efd60 => {
  { let v = 0x111830f0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x111830d4u32; cpu.push(v); }
  { let v: u32 = 0x112c5b90u32; cpu.ecx = v; }
  cpu.push(0x110efd7a); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110efd90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110efd90); }
 let mut pc: u32 = 0x110efd90;
 loop { match pc {
 0x110efd90 => {
  { let v: u32 = 0x112c5b90u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110efda0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110efda0); }
 let mut pc: u32 = 0x110efda0;
 loop { match pc {
 0x110efda0 => {
  cpu.push(0x110efda5); f_110efdb0(cpu);
  pc = 0x110efde0; continue;
 }
 0x110efde0 => {
  { let v = 0x110efdf0u32; cpu.push(v); }
  cpu.push(0x110efdea); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110efdb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110efdb0); }
 let mut pc: u32 = 0x110efdb0;
 loop { match pc {
 0x110efdb0 => {
  { let v = 0x11183120u32; cpu.push(v); }
  { let v = 0x1116cdf4u32; cpu.push(v); }
  { let v = 0x1116b004u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x111730d4u32; cpu.push(v); }
  { let v: u32 = 0x112c5e90u32; cpu.ecx = v; }
  cpu.push(0x110efdd0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110efdf0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110efdf0); }
 let mut pc: u32 = 0x110efdf0;
 loop { match pc {
 0x110efdf0 => {
  { let v: u32 = 0x112c5e90u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110efe00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110efe00); }
 let mut pc: u32 = 0x110efe00;
 loop { match pc {
 0x110efe00 => {
  cpu.push(0x110efe05); f_110efe10(cpu);
  pc = 0x110efe30; continue;
 }
 0x110efe30 => {
  { let v = 0x110efe40u32; cpu.push(v); }
  cpu.push(0x110efe3a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110efe10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110efe10); }
 let mut pc: u32 = 0x110efe10;
 loop { match pc {
 0x110efe10 => {
  { let v = 0x11183164u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11183154u32; cpu.push(v); }
  { let v: u32 = 0x112c6200u32; cpu.ecx = v; }
  cpu.push(0x110efe2a); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110efe40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110efe40); }
 let mut pc: u32 = 0x110efe40;
 loop { match pc {
 0x110efe40 => {
  { let v: u32 = 0x112c6200u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110efe50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110efe50); }
 let mut pc: u32 = 0x110efe50;
 loop { match pc {
 0x110efe50 => {
  cpu.push(0x110efe55); f_110efe60(cpu);
  pc = 0x110efe80; continue;
 }
 0x110efe80 => {
  { let v = 0x110efe90u32; cpu.push(v); }
  cpu.push(0x110efe8a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110efe60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110efe60); }
 let mut pc: u32 = 0x110efe60;
 loop { match pc {
 0x110efe60 => {
  { let v = 0x11183198u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1118318cu32; cpu.push(v); }
  { let v: u32 = 0x112c52c0u32; cpu.ecx = v; }
  cpu.push(0x110efe7a); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110efe90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110efe90); }
 let mut pc: u32 = 0x110efe90;
 loop { match pc {
 0x110efe90 => {
  { let v: u32 = 0x112c52c0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110efea0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110efea0); }
 let mut pc: u32 = 0x110efea0;
 loop { match pc {
 0x110efea0 => {
  cpu.push(0x110efea5); f_110efeb0(cpu);
  pc = 0x110efed0; continue;
 }
 0x110efed0 => {
  { let v = 0x110efee0u32; cpu.push(v); }
  cpu.push(0x110efeda); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110efeb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110efeb0); }
 let mut pc: u32 = 0x110efeb0;
 loop { match pc {
 0x110efeb0 => {
  { let v = 0x111831d4u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x111831c8u32; cpu.push(v); }
  { let v: u32 = 0x112c6690u32; cpu.ecx = v; }
  cpu.push(0x110efeca); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110efee0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110efee0); }
 let mut pc: u32 = 0x110efee0;
 loop { match pc {
 0x110efee0 => {
  { let v: u32 = 0x112c6690u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110efef0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110efef0); }
 let mut pc: u32 = 0x110efef0;
 loop { match pc {
 0x110efef0 => {
  cpu.push(0x110efef5); f_110eff00(cpu);
  pc = 0x110eff20; continue;
 }
 0x110eff20 => {
  { let v = 0x110eff30u32; cpu.push(v); }
  cpu.push(0x110eff2a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110eff00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110eff00); }
 let mut pc: u32 = 0x110eff00;
 loop { match pc {
 0x110eff00 => {
  { let v = 0x11183210u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11183204u32; cpu.push(v); }
  { let v: u32 = 0x112c5268u32; cpu.ecx = v; }
  cpu.push(0x110eff1a); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110eff30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110eff30); }
 let mut pc: u32 = 0x110eff30;
 loop { match pc {
 0x110eff30 => {
  { let v: u32 = 0x112c5268u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110eff40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110eff40); }
 let mut pc: u32 = 0x110eff40;
 loop { match pc {
 0x110eff40 => {
  cpu.push(0x110eff45); f_110eff50(cpu);
  pc = 0x110eff70; continue;
 }
 0x110eff70 => {
  { let v = 0x110eff80u32; cpu.push(v); }
  cpu.push(0x110eff7a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110eff50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110eff50); }
 let mut pc: u32 = 0x110eff50;
 loop { match pc {
 0x110eff50 => {
  { let v = 0x11183244u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11183238u32; cpu.push(v); }
  { let v: u32 = 0x112c51c8u32; cpu.ecx = v; }
  cpu.push(0x110eff6a); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110eff80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110eff80); }
 let mut pc: u32 = 0x110eff80;
 loop { match pc {
 0x110eff80 => {
  { let v: u32 = 0x112c51c8u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110eff90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110eff90); }
 let mut pc: u32 = 0x110eff90;
 loop { match pc {
 0x110eff90 => {
  cpu.push(0x110eff95); f_110effa0(cpu);
  pc = 0x110effd0; continue;
 }
 0x110effd0 => {
  { let v = 0x110effe0u32; cpu.push(v); }
  cpu.push(0x110effda); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110effa0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110effa0); }
 let mut pc: u32 = 0x110effa0;
 loop { match pc {
 0x110effa0 => {
  { let v = 0x11183290u32; cpu.push(v); }
  { let v = 0x11183280u32; cpu.push(v); }
  { let v = 0x1116bad4u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1118326cu32; cpu.push(v); }
  { let v: u32 = 0x112c6160u32; cpu.ecx = v; }
  cpu.push(0x110effc0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110effe0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110effe0); }
 let mut pc: u32 = 0x110effe0;
 loop { match pc {
 0x110effe0 => {
  { let v: u32 = 0x112c6160u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110efff0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110efff0); }
 let mut pc: u32 = 0x110efff0;
 loop { match pc {
 0x110efff0 => {
  cpu.push(0x110efff5); f_110f0000(cpu);
  pc = 0x110f0030; continue;
 }
 0x110f0030 => {
  { let v = 0x110f0040u32; cpu.push(v); }
  cpu.push(0x110f003a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f0000(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f0000); }
 let mut pc: u32 = 0x110f0000;
 loop { match pc {
 0x110f0000 => {
  { let v = 0x320u32; cpu.push(v); }
  { let v = 0x110f0060u32; cpu.push(v); }
  { let v = 0x111822d8u32; cpu.push(v); }
  { let v = 0x11178e68u32; cpu.push(v); }
  { let v = 0x111832dcu32; cpu.push(v); }
  { let v = 0x1116ff34u32; cpu.push(v); }
  { let v: u32 = 0x112c5c80u32; cpu.ecx = v; }
  cpu.push(0x110f0028); f_110656a0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f0040(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f0040); }
 let mut pc: u32 = 0x110f0040;
 loop { match pc {
 0x11065790 => {
  { let v: u32 = cpu.r32(0x11192ad8u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x110657da; continue; }
  pc = 0x1106579c; continue;
 }
 0x1106579c => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x28u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x24u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x11192ad8u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.zf { pc = 0x110657da; continue; }
  pc = 0x110657c1; continue;
 }
 0x110657c1 => {
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.eax)), cpu.esi); }
  if !cpu.zf { pc = 0x110657d3; continue; }
  pc = 0x110657c6; continue;
 }
 0x110657c6 => {
  { let v: u32 = 0x0u32; cpu.w32(0x20u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x11192ad8u32); cpu.ecx = v; }
  pc = 0x110657d3; continue;
 }
 0x110657d3 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.zf { pc = 0x110657c1; continue; }
  pc = 0x110657da; continue;
 }
 0x110657da => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110657f1; continue; }
  pc = 0x110657e1; continue;
 }
 0x110657e1 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110657e7); f_111398cf(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  pc = 0x110657f1; continue;
 }
 0x110657f1 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110f0040 => {
  { let v: u8 = cpu.r8(0x112c52bbu32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110f005e; continue; }
  pc = 0x110f004c; continue;
 }
 0x110f004c => {
  { let v: u8 = (cpu.ecx as u8) | (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x112c52bbu32, v); }
  { let v: u32 = 0x112c5c80u32; cpu.ecx = v; }
  pc = 0x11065790; continue;
 }
 0x110f005e => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f0060(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f0060); }
 let mut pc: u32 = 0x110f0060;
 loop { match pc {
 0x110f0060 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114f4fbu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x320u32; cpu.push(v); }
  cpu.push(0x110f0080); f_11065bd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110f00a9; continue; }
  pc = 0x110f0093; continue;
 }
 0x110f0093 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110f009a); f_110f00d0(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110f00a9 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f00c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f00c0); }
 let mut pc: u32 = 0x110f00c0;
 loop { match pc {
 0x110f00c0 => {
  { let v: u32 = 0x112c5c80u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f00d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f00d0); }
 let mut pc: u32 = 0x110f00d0;
 loop { match pc {
 0x110f00d0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114f5edu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x14u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f00f7); f_110b0140(cpu);
  { let v: u32 = 0x24cu32.wrapping_add(cpu.esi); cpu.ebp = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u8 = 0x1u8; cpu.w8(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x111531e8u32; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  cpu.push(0x110f0123); f_11006e90(cpu);
  { let v: u32 = 0x25cu32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v: u8 = 0x2u8; cpu.w8(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f0139); f_1100a100(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u8 = 0x3u8; cpu.w8(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x111531e8u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x110f014c); f_11006e90(cpu);
  { let v: u32 = 0x26cu32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v: u8 = 0x4u8; cpu.w8(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f0162); f_1100a100(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u8 = 0x5u8; cpu.w8(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x111531e8u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x110f0175); f_11006e90(cpu);
  { let v: u32 = 0x27cu32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v: u8 = 0x6u8; cpu.w8(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f018b); f_1100a100(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u8 = 0x7u8; cpu.w8(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x111531e8u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x110f019e); f_11006e90(cpu);
  { let v: u32 = 0x28cu32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v: u8 = 0x8u8; cpu.w8(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f01b4); f_1100a100(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u8 = 0x9u8; cpu.w8(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x111531e8u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x110f01c7); f_11006e90(cpu);
  { let v: u32 = 0x29cu32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v: u8 = 0xau8; cpu.w8(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f01dd); f_1100a100(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u8 = 0xbu8; cpu.w8(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x111531e8u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x110f01f0); f_11006e90(cpu);
  { let v: u32 = 0x2acu32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u8 = 0xcu8; cpu.w8(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x110f0208); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x2b0u32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u8 = 0xdu8; cpu.w8(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x110f0226); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x2b4u32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u8 = 0xeu8; cpu.w8(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x110f0244); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x2b8u32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u8 = 0xfu8; cpu.w8(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x110f0262); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x2bcu32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u8 = 0x10u8; cpu.w8(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x110f0280); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x2d0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x2d4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x2d8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x2dcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x2e0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x2e4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x2e8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x2ecu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x2f0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x2f4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x2f8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x2fcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x11156870u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x11197120u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u8 = 0x11u8; cpu.w8(0x2cu32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x110f0423; continue; }
  pc = 0x110f02e6; continue;
 }
 0x110f02e6 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x3u32; cpu.edi = v; }
  { let v: u32 = 0x13cu32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x42c80000u32; cpu.w32(0x300u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x16cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x304u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2dcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x130u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x2e0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x2e4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x2e8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x2ecu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x2f0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x29cu32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x308u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x2ccu32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110f037b); f_11006e90(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x110f0383); f_11006e90(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x25cu32.wrapping_add(cpu.esi); cpu.ecx = v; }
  cpu.push(0x110f038f); f_11006e90(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x28cu32.wrapping_add(cpu.esi); cpu.ecx = v; }
  cpu.push(0x110f039b); f_11006e90(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x26cu32.wrapping_add(cpu.esi); cpu.ecx = v; }
  cpu.push(0x110f03a7); f_11006e90(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x27cu32.wrapping_add(cpu.esi); cpu.ecx = v; }
  cpu.push(0x110f03b3); f_11006e90(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x30cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x314u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x2c0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x2u32; cpu.w32(0x2c4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x2c8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edi; cpu.w32(0xa4u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110f03e3); f_110768b0(cpu);
  { cpu.and8(cpu.r8(0x14u32.wrapping_add(cpu.esi)), 0x1u8); }
  if cpu.zf { pc = 0x110f0423; continue; }
  pc = 0x110f03e9; continue;
 }
 0x110f03e9 => {
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x110f03f0); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u8 = 0x12u8; cpu.w8(0x2cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110f040e; continue; }
  pc = 0x110f0400; continue;
 }
 0x110f0400 => {
  { let v = 0x111940b8u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110f040c); f_110a01f0(cpu);
  pc = 0x110f0410; continue;
 }
 0x110f040e => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x110f0410; continue;
 }
 0x110f0410 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0xbf800000u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u8 = 0x11u8; cpu.w8(0x38u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f0423); f_110a26b0(cpu);
  pc = 0x110f0423; continue;
 }
 0x110f0423 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f0440(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f0440); }
 let mut pc: u32 = 0x110f0440;
 loop { match pc {
 0x110f0440 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x110f0448); f_110f0460(cpu);
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.esp)), 0x1u8); }
  if cpu.zf { pc = 0x110f0458; continue; }
  pc = 0x110f044f; continue;
 }
 0x110f044f => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110f0455); f_11065c10(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x110f0458; continue;
 }
 0x110f0458 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f0460(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f0460); }
 let mut pc: u32 = 0x110f0460;
 loop { match pc {
 0x110f0460 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114f6a2u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x11156870u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x30cu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  { let v: u32 = 0xbu32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110f04a6; continue; }
  pc = 0x110f0499; continue;
 }
 0x110f0499 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x110f04a0); cpu.call(t);
  { let v: u32 = cpu.ebx; cpu.w32(0x30cu32.wrapping_add(cpu.esi), v); }
  pc = 0x110f04a6; continue;
 }
 0x110f04a6 => {
  { let v: u32 = cpu.r32(0x2bcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u8 = 0xau8; cpu.w8(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x110f04cf; continue; }
  pc = 0x110f04b5; continue;
 }
 0x110f04b5 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  if !cpu.sf { pc = 0x110f04c9; continue; }
  pc = 0x110f04be; continue;
 }
 0x110f04be => {
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x110f04c9; continue; }
  pc = 0x110f04c2; continue;
 }
 0x110f04c2 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x110f04c9); f_11007780(cpu);
  pc = 0x110f04c9; continue;
 }
 0x110f04c9 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x2bcu32.wrapping_add(cpu.esi), v); }
  pc = 0x110f04cf; continue;
 }
 0x110f04cf => {
  { let v: u32 = cpu.r32(0x2b8u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u8 = 0x9u8; cpu.w8(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x110f04f8; continue; }
  pc = 0x110f04de; continue;
 }
 0x110f04de => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  if !cpu.sf { pc = 0x110f04f2; continue; }
  pc = 0x110f04e7; continue;
 }
 0x110f04e7 => {
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x110f04f2; continue; }
  pc = 0x110f04eb; continue;
 }
 0x110f04eb => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x110f04f2); f_11007780(cpu);
  pc = 0x110f04f2; continue;
 }
 0x110f04f2 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x2b8u32.wrapping_add(cpu.esi), v); }
  pc = 0x110f04f8; continue;
 }
 0x110f04f8 => {
  { let v: u32 = cpu.r32(0x2b4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u8 = 0x8u8; cpu.w8(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x110f0521; continue; }
  pc = 0x110f0507; continue;
 }
 0x110f0507 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  if !cpu.sf { pc = 0x110f051b; continue; }
  pc = 0x110f0510; continue;
 }
 0x110f0510 => {
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x110f051b; continue; }
  pc = 0x110f0514; continue;
 }
 0x110f0514 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x110f051b); f_11007780(cpu);
  pc = 0x110f051b; continue;
 }
 0x110f051b => {
  { let v: u32 = cpu.ebx; cpu.w32(0x2b4u32.wrapping_add(cpu.esi), v); }
  pc = 0x110f0521; continue;
 }
 0x110f0521 => {
  { let v: u32 = cpu.r32(0x2b0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u8 = 0x7u8; cpu.w8(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x110f054a; continue; }
  pc = 0x110f0530; continue;
 }
 0x110f0530 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  if !cpu.sf { pc = 0x110f0544; continue; }
  pc = 0x110f0539; continue;
 }
 0x110f0539 => {
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x110f0544; continue; }
  pc = 0x110f053d; continue;
 }
 0x110f053d => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x110f0544); f_11007780(cpu);
  pc = 0x110f0544; continue;
 }
 0x110f0544 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x2b0u32.wrapping_add(cpu.esi), v); }
  pc = 0x110f054a; continue;
 }
 0x110f054a => {
  { let v: u32 = cpu.r32(0x2acu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u8 = 0x6u8; cpu.w8(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x110f0573; continue; }
  pc = 0x110f0559; continue;
 }
 0x110f0559 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  if !cpu.sf { pc = 0x110f056d; continue; }
  pc = 0x110f0562; continue;
 }
 0x110f0562 => {
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x110f056d; continue; }
  pc = 0x110f0566; continue;
 }
 0x110f0566 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x110f056d); f_11007780(cpu);
  pc = 0x110f056d; continue;
 }
 0x110f056d => {
  { let v: u32 = cpu.ebx; cpu.w32(0x2acu32.wrapping_add(cpu.esi), v); }
  pc = 0x110f0573; continue;
 }
 0x110f0573 => {
  { let v: u32 = cpu.r32(0x2a8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x29cu32.wrapping_add(cpu.esi); cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u8 = 0x5u8; cpu.w8(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x111531f8u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  if cpu.zf { pc = 0x110f0599; continue; }
  pc = 0x110f058e; continue;
 }
 0x110f058e => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110f0596); f_11006df0(cpu);
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.edi), v); }
  pc = 0x110f0599; continue;
 }
 0x110f0599 => {
  { let v: u32 = cpu.r32(0x298u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x28cu32.wrapping_add(cpu.esi); cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u8 = 0x4u8; cpu.w8(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x111531f8u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  if cpu.zf { pc = 0x110f05bf; continue; }
  pc = 0x110f05b4; continue;
 }
 0x110f05b4 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110f05bc); f_11006df0(cpu);
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.edi), v); }
  pc = 0x110f05bf; continue;
 }
 0x110f05bf => {
  { let v: u32 = cpu.r32(0x288u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x27cu32.wrapping_add(cpu.esi); cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u8 = 0x3u8; cpu.w8(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x111531f8u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  if cpu.zf { pc = 0x110f05e5; continue; }
  pc = 0x110f05da; continue;
 }
 0x110f05da => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110f05e2); f_11006df0(cpu);
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.edi), v); }
  pc = 0x110f05e5; continue;
 }
 0x110f05e5 => {
  { let v: u32 = cpu.r32(0x278u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x26cu32.wrapping_add(cpu.esi); cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u8 = 0x2u8; cpu.w8(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x111531f8u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  if cpu.zf { pc = 0x110f060b; continue; }
  pc = 0x110f0600; continue;
 }
 0x110f0600 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110f0608); f_11006df0(cpu);
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.edi), v); }
  pc = 0x110f060b; continue;
 }
 0x110f060b => {
  { let v: u32 = cpu.r32(0x268u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x25cu32.wrapping_add(cpu.esi); cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u8 = 0x1u8; cpu.w8(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x111531f8u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  if cpu.zf { pc = 0x110f0631; continue; }
  pc = 0x110f0626; continue;
 }
 0x110f0626 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110f062e); f_11006df0(cpu);
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.edi), v); }
  pc = 0x110f0631; continue;
 }
 0x110f0631 => {
  { let v: u32 = cpu.r32(0x258u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x24cu32.wrapping_add(cpu.esi); cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x111531f8u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  if cpu.zf { pc = 0x110f0656; continue; }
  pc = 0x110f064b; continue;
 }
 0x110f064b => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110f0653); f_11006df0(cpu);
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.edi), v); }
  pc = 0x110f0656; continue;
 }
 0x110f0656 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f0665); f_110b01b0(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f0680(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f0680); }
 let mut pc: u32 = 0x110f0680;
 loop { match pc {
 0x110f0680 => {
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x13cu32.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x13cu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x2dcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2e0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x130u32.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x2e4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x2e8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2ecu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x2f0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f0700(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f0700); }
 let mut pc: u32 = 0x110f0700;
 loop { match pc {
 0x110f0700 => {
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f07b5; continue; }
  pc = 0x110f071c; continue;
 }
 0x110f071c => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f07b5; continue; }
  pc = 0x110f0727; continue;
 }
 0x110f0727 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f073a; continue; }
  pc = 0x110f072b; continue;
 }
 0x110f072b => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f0737); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f073a; continue;
 }
 0x110f073a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f0742); f_1109df30(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110f0750; continue; }
  pc = 0x110f0746; continue;
 }
 0x110f0746 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  let t = cpu.r32(0x60u32.wrapping_add(cpu.edx)); cpu.push(0x110f0750); cpu.call(t);
  pc = 0x110f0750; continue;
 }
 0x110f0750 => {
  { let v: u32 = 0x13cu32.wrapping_add(cpu.edi); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x13cu32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x2dcu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = 0x130u32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x2e0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x2e4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x2e8u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x2ecu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x2f0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f07b5 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f07c1); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x110f0750; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f07d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f07d0); }
 let mut pc: u32 = 0x110f07d0;
 loop { match pc {
 0x110f07d0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  let t = cpu.r32(0x64u32.wrapping_add(cpu.eax)); cpu.push(0x110f07db); cpu.call(t);
  { let v: u32 = 0x13cu32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x13cu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x2dcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x130u32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2e0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x2e4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2e8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x2ecu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x2f0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f0840(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f0840); }
 let mut pc: u32 = 0x110f0840;
 loop { match pc {
 0x110f0840 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114f6ecu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x3cu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x5cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110f0869); f_110a1850(cpu);
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.ebp, cpu.ebx); }
  if cpu.zf { pc = 0x110f09b3; continue; }
  pc = 0x110f0875; continue;
 }
 0x110f0875 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x110f087d); f_110e9cf0(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110f09b3; continue; }
  pc = 0x110f0885; continue;
 }
 0x110f0885 => {
  { cpu.sub32(cpu.r32(0x2a8u32.wrapping_add(cpu.esi)), cpu.ebx); }
  if cpu.zf { pc = 0x110f098c; continue; }
  pc = 0x110f0891; continue;
 }
 0x110f0891 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0x29cu32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x70u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110f08a7); f_11028990(cpu);
  cpu.push(0x110f08ac); f_11070da0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x110f098c; continue; }
  pc = 0x110f08b7; continue;
 }
 0x110f08b7 => {
  { let v: u32 = cpu.r32(0x14cu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x111832ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f08cb); f_110a18f0(cpu);
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x110f08d2); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5cu32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = cpu.ebx; cpu.w32(0x54u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110f08ef; continue; }
  pc = 0x110f08e1; continue;
 }
 0x110f08e1 => {
  { let v = 0x11193fc8u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110f08ed); f_110a01f0(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x110f08ef; continue;
 }
 0x110f08ef => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x54u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110f093f; continue; }
  pc = 0x110f08fe; continue;
 }
 0x110f08fe => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x110f0905); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x5cu32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = 0x1u32; cpu.w32(0x54u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110f092b; continue; }
  pc = 0x110f091a; continue;
 }
 0x110f091a => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x110f0927); f_11028fc0(cpu);
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  pc = 0x110f092d; continue;
 }
 0x110f092b => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x110f092d; continue;
 }
 0x110f092d => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x58u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x110f093f); f_11028600(cpu);
  pc = 0x110f093f; continue;
 }
 0x110f093f => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x2cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110f0949); f_1109d4a0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x2u32; cpu.w32(0x58u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f095e); f_110287d0(cpu);
  { let v: u32 = 0x34u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x3u32; cpu.w32(0x54u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f096f); f_11001840(cpu);
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x54u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f0980); f_11065c90(cpu);
  { let v: u32 = cpu.r32(0x2a8u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f098c); f_110a21f0(cpu);
  pc = 0x110f098c; continue;
 }
 0x110f098c => {
  { let v: u32 = cpu.r32(0x2a8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x29cu32.wrapping_add(cpu.esi); cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if cpu.zf { pc = 0x110f09b3; continue; }
  pc = 0x110f099c; continue;
 }
 0x110f099c => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110f09a8; continue; }
  pc = 0x110f09a0; continue;
 }
 0x110f09a0 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110f09a8); f_11006df0(cpu);
  pc = 0x110f09a8; continue;
 }
 0x110f09a8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.edi), v); }
  cpu.push(0x110f09b3); f_1100c940(cpu);
  pc = 0x110f09b3; continue;
 }
 0x110f09b3 => {
  { let v: u32 = cpu.r32(0x2ccu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110f0b0c; continue; }
  pc = 0x110f09c1; continue;
 }
 0x110f09c1 => {
  { let v: u32 = cpu.r32(0x30cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110f0a22; continue; }
  pc = 0x110f09cb; continue;
 }
 0x110f09cb => {
  { let v = 0x50u32; cpu.push(v); }
  { let v: u32 = 0x1u32; cpu.w32(0x31cu32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110f09dc); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5cu32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x4u32; cpu.w32(0x54u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110f09fd; continue; }
  pc = 0x110f09ef; continue;
 }
 0x110f09ef => {
  { let v = 0x112c5b90u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110f09fb); f_110a01f0(cpu);
  pc = 0x110f09ff; continue;
 }
 0x110f09fd => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x110f09ff; continue;
 }
 0x110f09ff => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x60u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f0a13); f_110a26b0(cpu);
  { let v: u32 = 0x0u32; cpu.w32(0x2ccu32.wrapping_add(cpu.esi), v); }
  pc = 0x110f0b80; continue;
 }
 0x110f0a22 => {
  { let v = cpu.rf32(0x308u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf32(0x5cu32.wrapping_add(cpu.esp), v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if cpu.zf { pc = 0x110f0aab; continue; }
  pc = 0x110f0a39; continue;
 }
 0x110f0a39 => {
  { let v: u32 = 0x130u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x130u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x2e8u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v = cpu.st(0) - cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(3); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(4); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(2); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(3); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0).sqrt(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.set_st(3, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(0) / cpu.rf32(0x300u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x5cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x110f0aab; continue;
 }
 0x110f0aab => {
  { let v: u32 = cpu.r32(0x5cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = 0x112c5700u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x2dcu32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x31cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x2e8u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x2e8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110f0b00); f_110b0a70(cpu);
  { let v: u32 = 0x0u32; cpu.w32(0x2ccu32.wrapping_add(cpu.esi), v); }
  pc = 0x110f0b80; continue;
 }
 0x110f0b0c => {
  { let v: u32 = cpu.r32(0x2a8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110f0b80; continue; }
  pc = 0x110f0b16; continue;
 }
 0x110f0b16 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0x29cu32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x70u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110f0b2c); f_11028990(cpu);
  cpu.push(0x110f0b31); f_110a35f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110f0b80; continue; }
  pc = 0x110f0b38; continue;
 }
 0x110f0b38 => {
  { let v: u32 = cpu.r32(0x31cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110f0b80; continue; }
  pc = 0x110f0b42; continue;
 }
 0x110f0b42 => {
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x110f0b49); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5cu32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x5u32; cpu.w32(0x54u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110f0b6a; continue; }
  pc = 0x110f0b5c; continue;
 }
 0x110f0b5c => {
  { let v = 0x112c5700u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110f0b68); f_110a01f0(cpu);
  pc = 0x110f0b6c; continue;
 }
 0x110f0b6a => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x110f0b6c; continue;
 }
 0x110f0b6c => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x60u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f0b80); f_110a26b0(cpu);
  pc = 0x110f0b80; continue;
 }
 0x110f0b80 => {
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x48u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f0ba0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f0ba0); }
 let mut pc: u32 = 0x110f0ba0;
 loop { match pc {
 0x110f0ba0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114f726u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x34u32); cpu.esp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = 0x13cu32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x31cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x2ccu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x2dcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x130u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x2e0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x2e4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x2e8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x2ecu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x2f0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x2a8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if cpu.zf { pc = 0x110f0d6f; continue; }
  pc = 0x110f0c30; continue;
 }
 0x110f0c30 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x110f0c38); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  { let v: u32 = cpu.ebp; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110f0c57; continue; }
  pc = 0x110f0c47; continue;
 }
 0x110f0c47 => {
  { let v = 0x11193fc8u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110f0c53); f_110a01f0(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x110f0c59; continue;
 }
 0x110f0c57 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x110f0c59; continue;
 }
 0x110f0c59 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x4cu32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x110f0ca6; continue; }
  pc = 0x110f0c69; continue;
 }
 0x110f0c69 => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x110f0c70); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.edi, cpu.ebp); }
  { let v: u32 = 0x1u32; cpu.w32(0x4cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110f0c92; continue; }
  pc = 0x110f0c85; continue;
 }
 0x110f0c85 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x110f0c8e); f_11028fc0(cpu);
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  pc = 0x110f0c94; continue;
 }
 0x110f0c92 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x110f0c94; continue;
 }
 0x110f0c94 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x50u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x110f0ca6); f_11028600(cpu);
  pc = 0x110f0ca6; continue;
 }
 0x110f0ca6 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110f0cb0); f_1109d4a0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = 0x2u32; cpu.w32(0x4cu32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), cpu.ebp); }
  if !cpu.zf { pc = 0x110f0cc8; continue; }
  pc = 0x110f0cbf; continue;
 }
 0x110f0cbf => {
  { let v = 0xau32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110f0cc8); f_11028600(cpu);
  pc = 0x110f0cc8; continue;
 }
 0x110f0cc8 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if !cpu.zf { pc = 0x110f0cdd; continue; }
  pc = 0x110f0cd2; continue;
 }
 0x110f0cd2 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110f0cdd); f_11028600(cpu);
  pc = 0x110f0cdd; continue;
 }
 0x110f0cdd => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.ecx = v; }
  cpu.push(0x110f0cf2); f_11028e20(cpu);
  { let v: u32 = cpu.inc32(cpu.r32(0x4u32.wrapping_add(cpu.edi))); cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x3u32; cpu.w32(0x4cu32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebp); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  if cpu.zf { pc = 0x110f0d0f; continue; }
  pc = 0x110f0d06; continue;
 }
 0x110f0d06 => {
  cpu.push(0x110f0d0b); f_11006d80(cpu);
  { let v: u32 = cpu.ebp; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  pc = 0x110f0d0f; continue;
 }
 0x110f0d0f => {
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f0d20); f_11065c90(cpu);
  { let v: u32 = cpu.r32(0x2a8u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f0d2c); f_110a21f0(cpu);
  { let v: u32 = cpu.r32(0x2a8u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x29cu32.wrapping_add(cpu.esi); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.ebp); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  if cpu.zf { pc = 0x110f0d6f; continue; }
  pc = 0x110f0d3d; continue;
 }
 0x110f0d3d => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if !cpu.zf { pc = 0x110f0d54; continue; }
  pc = 0x110f0d44; continue;
 }
 0x110f0d44 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.edx)), cpu.eax); }
  if !cpu.zf { pc = 0x110f0d4e; continue; }
  pc = 0x110f0d49; continue;
 }
 0x110f0d49 => {
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x110f0d6c; continue;
 }
 0x110f0d4e => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x110f0d54; continue;
 }
 0x110f0d54 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x110f0d6c; continue;
 }
 0x110f0d6c => {
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x110f0d6f; continue;
 }
 0x110f0d6f => {
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x40u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f0d90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f0d90); }
 let mut pc: u32 = 0x110f0d90;
 loop { match pc {
 0x110f0d90 => {
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x2ccu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x110f0de1; continue; }
  pc = 0x110f0dae; continue;
 }
 0x110f0dae => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f0de1; continue; }
  pc = 0x110f0db5; continue;
 }
 0x110f0db5 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f0dc8; continue; }
  pc = 0x110f0db9; continue;
 }
 0x110f0db9 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f0dc5); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f0dc8; continue;
 }
 0x110f0dc8 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110f0dd5); f_1109dc90(cpu);
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  pc = 0x110f0e01; continue;
 }
 0x110f0de1 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f0ded); f_110a18f0(cpu);
  { let v: u32 = cpu.r32(0x11196960u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x110f0e01; continue;
 }
 0x110f0e01 => {
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.esp; cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  let t = cpu.r32(0x38u32.wrapping_add(cpu.edi)); cpu.push(0x110f0e15); cpu.call(t);
  { let v: u32 = 0x13cu32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x2dcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x2e0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x2e4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f0e50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f0e50); }
 let mut pc: u32 = 0x110f0e50;
 loop { match pc {
 0x110f0e50 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.ebp); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  if cpu.zf { pc = 0x110f0eb6; continue; }
  pc = 0x110f0e68; continue;
 }
 0x110f0e68 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f0eb6; continue; }
  pc = 0x110f0e6f; continue;
 }
 0x110f0e6f => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f0e82; continue; }
  pc = 0x110f0e73; continue;
 }
 0x110f0e73 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f0e7f); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f0e82; continue;
 }
 0x110f0e82 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f0e8a); f_1109db90(cpu);
  { let a = cpu.st(0); let b = cpu.rf32(0x1115324cu32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if cpu.zf { pc = 0x110f0ee4; continue; }
  pc = 0x110f0e97; continue;
 }
 0x110f0e97 => {
  { let v: u32 = cpu.ebp; cpu.w32(0x2f4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x2f8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x42b40000u32; cpu.w32(0x2fcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f0eb6 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f0ec2); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x110f0ecb; continue;
 }
 0x110f0ecb => {
  { let v = cpu.st(0); cpu.wf32(0x2f8u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.ebp; cpu.w32(0x2f4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x2fcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f0ee4 => {
  { let a = cpu.st(0); let b = cpu.rf32(0x11153350u32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if cpu.zf { pc = 0x110f0ecb; continue; }
  pc = 0x110f0ef1; continue;
 }
 0x110f0ef1 => {
  { let v: u32 = cpu.ebp; cpu.w32(0x2f4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x2f8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0xc2b40000u32; cpu.w32(0x2fcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f0f10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f0f10); }
 let mut pc: u32 = 0x110f0f10;
 loop { match pc {
 0x110f0f10 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = 0x1u32; cpu.ebp = v; }
  if cpu.zf { pc = 0x110f0f4c; continue; }
  pc = 0x110f0f26; continue;
 }
 0x110f0f26 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.sf != cpu.of) { pc = 0x110f0f4c; continue; }
  pc = 0x110f0f2d; continue;
 }
 0x110f0f2d => {
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.sf == cpu.of) { pc = 0x110f0f40; continue; }
  pc = 0x110f0f31; continue;
 }
 0x110f0f31 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f0f3d); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f0f40; continue;
 }
 0x110f0f40 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f0f48); f_1109d800(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x110f0f60; continue;
 }
 0x110f0f4c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f0f58); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  pc = 0x110f0f60; continue;
 }
 0x110f0f60 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.push(0x110f0f68); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x14u32.wrapping_add(cpu.edx)); cpu.push(0x110f0f6f); cpu.call(t);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xb8u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x110f0fac; continue; }
  pc = 0x110f0f7c; continue;
 }
 0x110f0f7c => {
  { let v: u32 = cpu.r32(0x1acu32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u8 = (cpu.edx as u8) | 0x80u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx; cpu.w32(0x1acu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x264u32.wrapping_add(cpu.eax)), cpu.ebp); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x110f0f9c; continue; }
  pc = 0x110f0f96; continue;
 }
 0x110f0f96 => {
  { let v: u32 = cpu.or32(cpu.r32(0x1f8u32.wrapping_add(cpu.eax)), cpu.ebp); cpu.w32(0x1f8u32.wrapping_add(cpu.eax), v); }
  pc = 0x110f0f9c; continue;
 }
 0x110f0f9c => {
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110f0fa5); f_110768b0(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f0fac => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x110f0ff4; continue; }
  pc = 0x110f0fb0; continue;
 }
 0x110f0fb0 => {
  { let v = 0x11178424u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f0fbb); f_1113a1d0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110f0ff4; continue; }
  pc = 0x110f0fc2; continue;
 }
 0x110f0fc2 => {
  { let v = 0x1116ff4cu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f0fcd); f_1113a1d0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110f0fe4; continue; }
  pc = 0x110f0fd4; continue;
 }
 0x110f0fd4 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110f0fdd); f_110768b0(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f0fe4 => {
  { let v = 0x3u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110f0fed); f_110768b0(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f0ff4 => {
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110f0ffd); f_110768b0(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f1010(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f1010); }
 let mut pc: u32 = 0x110f1010;
 loop { match pc {
 0x110f1010 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114f76cu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x30u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0x1u32; cpu.edi = v; }
  if cpu.zf { pc = 0x110f10a8; continue; }
  pc = 0x110f1042; continue;
 }
 0x110f1042 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if (cpu.sf != cpu.of) { pc = 0x110f10a8; continue; }
  pc = 0x110f1049; continue;
 }
 0x110f1049 => {
  { cpu.sub32(cpu.eax, cpu.edi); }
  if (cpu.sf == cpu.of) { pc = 0x110f105c; continue; }
  pc = 0x110f104d; continue;
 }
 0x110f104d => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f1059); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f105c; continue;
 }
 0x110f105c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f1064); f_1109df30(cpu);
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x110f1266; continue; }
  pc = 0x110f106e; continue;
 }
 0x110f106e => {
  { let v: u32 = cpu.r32(0x14cu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110f107e); f_11075170(cpu);
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x110f1085); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x50u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.esi); }
  { let v: u32 = cpu.esi; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110f10bc; continue; }
  pc = 0x110f1094; continue;
 }
 0x110f1094 => {
  { let v = 0x112c9a48u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110f10a0); f_110a01f0(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x50u32.wrapping_add(cpu.esp), v); }
  pc = 0x110f10c2; continue;
 }
 0x110f10a8 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f10b4); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x110f1266; continue;
 }
 0x110f10bc => {
  { let v: u32 = cpu.esi; cpu.w32(0x50u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.ebx = v; }
  pc = 0x110f10c2; continue;
 }
 0x110f10c2 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x112cd7bcu32); cpu.ecx = v; }
  { let v: u32 = cpu.ebp | 0xffffffffu32; cpu.ebp = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  { let v: u32 = cpu.ebp; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x110f11e6; continue; }
  pc = 0x110f10de; continue;
 }
 0x110f10de => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x110f10e5); f_11139d50(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x110f10f6; continue; }
  pc = 0x110f10ec; continue;
 }
 0x110f10ec => {
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x110f10f6; continue;
 }
 0x110f10f6 => {
  { let v: u32 = cpu.ebp; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x20u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ebp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { cpu.and32(cpu.ebp, cpu.ebp); }
  if !cpu.zf { pc = 0x110f1159; continue; }
  pc = 0x110f1106; continue;
 }
 0x110f1106 => {
  { let v = 0x28u32; cpu.push(v); }
  cpu.push(0x110f110d); f_11139d50(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x50u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x2u32; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110f1148; continue; }
  pc = 0x110f1120; continue;
 }
 0x110f1120 => {
  { let v = 0x11006f10u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = 0x1100d6a0u32; cpu.push(v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax); cpu.edi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x24u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f1139); f_11139ec9(cpu);
  { let v: u32 = 0xffffffffu32; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x110f11e6; continue;
 }
 0x110f1148 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x110f11e6; continue;
 }
 0x110f1159 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110f1163; continue; }
  pc = 0x110f1160; continue;
 }
 0x110f1160 => {
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x110f1163; continue;
 }
 0x110f1163 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(8)); cpu.edx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.edx.wrapping_mul(4)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110f1176); f_11139d50(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x3u32; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110f11a5; continue; }
  pc = 0x110f1189; continue;
 }
 0x110f1189 => {
  { let v = 0x11006f10u32; cpu.push(v); }
  { let v = 0x1100d6a0u32; cpu.push(v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax); cpu.ebx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x24u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x110f11a1); f_11139ec9(cpu);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  pc = 0x110f11a7; continue;
 }
 0x110f11a5 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x110f11a7; continue;
 }
 0x110f11a7 => {
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110f11d4; continue; }
  pc = 0x110f11ba; continue;
 }
 0x110f11ba => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x110f11bc; continue;
 }
 0x110f11bc => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ebp.wrapping_mul(1)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edi); cpu.ecx = v; }
  cpu.push(0x110f11c9); f_11028e20(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x24u32); cpu.edi = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f11bc; continue; }
  pc = 0x110f11d4; continue;
 }
 0x110f11d4 => {
  { cpu.and32(cpu.ebp, cpu.ebp); }
  if cpu.zf { pc = 0x110f11e2; continue; }
  pc = 0x110f11d8; continue;
 }
 0x110f11d8 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = 0x3u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x110f11e2); cpu.call(t);
  pc = 0x110f11e2; continue;
 }
 0x110f11e2 => {
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  pc = 0x110f11e6; continue;
 }
 0x110f11e6 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110f11f4); f_1109d4a0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = 0x4u32; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), 0x0u32); }
  if !cpu.zf { pc = 0x110f120d; continue; }
  pc = 0x110f1204; continue;
 }
 0x110f1204 => {
  { let v = 0xau32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110f120d); f_11028600(cpu);
  pc = 0x110f120d; continue;
 }
 0x110f120d => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if !cpu.zf { pc = 0x110f1222; continue; }
  pc = 0x110f1217; continue;
 }
 0x110f1217 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110f1222); f_11028600(cpu);
  pc = 0x110f1222; continue;
 }
 0x110f1222 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.ecx = v; }
  cpu.push(0x110f1237); f_11028e20(cpu);
  { let v: u32 = cpu.inc32(cpu.r32(0x4u32.wrapping_add(cpu.esi))); cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x5u32; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f124b); f_11001840(cpu);
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f125c); f_11065c90(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f1266); f_110a21f0(cpu);
  pc = 0x110f1266; continue;
 }
 0x110f1266 => {
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x3cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f1280(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f1280); }
 let mut pc: u32 = 0x110f1280;
 loop { match pc {
 0x110f1280 => {
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x304u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x2ccu32.wrapping_add(cpu.esi), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110f12bc; continue; }
  pc = 0x110f129a; continue;
 }
 0x110f129a => {
  { let v: u32 = cpu.r32(0x14cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x11183338u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110f12b2); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f12bc => {
  { let v: u32 = cpu.r32(0x148u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x110f12cc); f_11089fd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x304u32.wrapping_add(cpu.esi), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110f1304; continue; }
  pc = 0x110f12d9; continue;
 }
 0x110f12d9 => {
  { let v: u32 = cpu.r32(0x148u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x11183318u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110f12fa); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f1304 => {
  { let v: u32 = cpu.eax.wrapping_add(0x80u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x2e8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x2ecu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x2f0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f1340(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f1340); }
 let mut pc: u32 = 0x110f1340;
 loop { match pc {
 0x110f1340 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x24u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = 0x1u32; cpu.ebp = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x110f135a); f_110a1af0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.ebx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110f1520; continue; }
  pc = 0x110f1365; continue;
 }
 0x110f1365 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x110f13a2; continue; }
  pc = 0x110f1369; continue;
 }
 0x110f1369 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.sf != cpu.of) { pc = 0x110f13a2; continue; }
  pc = 0x110f1370; continue;
 }
 0x110f1370 => {
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.sf == cpu.of) { pc = 0x110f1383; continue; }
  pc = 0x110f1374; continue;
 }
 0x110f1374 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f1380); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f1383; continue;
 }
 0x110f1383 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110f1390); f_1109dc90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  pc = 0x110f13ca; continue;
 }
 0x110f13a2 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f13ae); f_110a18f0(cpu);
  { let v: u32 = cpu.r32(0x11196960u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  pc = 0x110f13ca; continue;
 }
 0x110f13ca => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x2e8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x2ecu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x2f0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x128u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110f1497; continue; }
  pc = 0x110f13f6; continue;
 }
 0x110f13f6 => {
  { let v: u32 = 0x80u32.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x2e8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x2ecu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x2f0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v = cpu.st(0); cpu.wf32(0x34u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x2cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v = cpu.st(0); cpu.wf32(0x38u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x30u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v = cpu.st(0); cpu.wf32(0x3cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110f1475); f_11076d90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x130u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x134u32.wrapping_add(cpu.esi), v); }
  pc = 0x110f14c1; continue;
 }
 0x110f1497 => {
  { let v: u32 = cpu.r32(0x2e8u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x2ecu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x2f0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x130u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x134u32.wrapping_add(cpu.esi), v); }
  pc = 0x110f14c1; continue;
 }
 0x110f14c1 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = cpu.eax; cpu.w32(0x138u32.wrapping_add(cpu.esi), v); }
  if cpu.zf { pc = 0x110f16c0; continue; }
  pc = 0x110f14cf; continue;
 }
 0x110f14cf => {
  { let v: u32 = 0x10u32; cpu.edi = v; }
  pc = 0x110f14d4; continue;
 }
 0x110f14d4 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x20u32.wrapping_add(cpu.edx)); cpu.push(0x110f14db); cpu.call(t);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x80u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x6cu32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x84u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x88u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1acu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx | cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1acu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x120u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x110f14d4; continue; }
  pc = 0x110f1516; continue;
 }
 0x110f1516 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x24u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f1520 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x110f1548; continue; }
  pc = 0x110f1524; continue;
 }
 0x110f1524 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.sf != cpu.of) { pc = 0x110f1548; continue; }
  pc = 0x110f152b; continue;
 }
 0x110f152b => {
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.sf == cpu.of) { pc = 0x110f153e; continue; }
  pc = 0x110f152f; continue;
 }
 0x110f152f => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f153b); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f153e; continue;
 }
 0x110f153e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f1546); f_1109df30(cpu);
  pc = 0x110f1559; continue;
 }
 0x110f1548 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f1554); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x110f1559; continue;
 }
 0x110f1559 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0x304u32.wrapping_add(cpu.esi), v); }
  if cpu.zf { pc = 0x110f16c0; continue; }
  pc = 0x110f1567; continue;
 }
 0x110f1567 => {
  { let v: u32 = cpu.eax.wrapping_add(0x130u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2e8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x2ecu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x2f0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x128u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.edx; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110f1645; continue; }
  pc = 0x110f15a4; continue;
 }
 0x110f15a4 => {
  { let v: u32 = 0x80u32.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x2e8u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x34u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x2ecu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x2f0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x1cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x38u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x2cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x3cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x30u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.st(0); cpu.wf32(0x24u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110f1623); f_11076d90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x130u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x134u32.wrapping_add(cpu.esi), v); }
  pc = 0x110f166f; continue;
 }
 0x110f1645 => {
  { let v: u32 = cpu.r32(0x2e8u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x2ecu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x2f0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x130u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x134u32.wrapping_add(cpu.esi), v); }
  pc = 0x110f166f; continue;
 }
 0x110f166f => {
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = cpu.eax; cpu.w32(0x138u32.wrapping_add(cpu.esi), v); }
  if cpu.zf { pc = 0x110f16c0; continue; }
  pc = 0x110f1679; continue;
 }
 0x110f1679 => {
  { let v: u32 = 0x10u32; cpu.edi = v; }
  pc = 0x110f167e; continue;
 }
 0x110f167e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x20u32.wrapping_add(cpu.edx)); cpu.push(0x110f1685); cpu.call(t);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x80u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x6cu32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x84u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x88u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1acu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx | cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1acu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x120u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x110f167e; continue; }
  pc = 0x110f16c0; continue;
 }
 0x110f16c0 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x24u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f16d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f16d0); }
 let mut pc: u32 = 0x110f16d0;
 loop { match pc {
 0x110f16d0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x2ccu32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x110f16f0); f_110a1af0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110f1788; continue; }
  pc = 0x110f16fb; continue;
 }
 0x110f16fb => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x110f1738; continue; }
  pc = 0x110f16ff; continue;
 }
 0x110f16ff => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.sf != cpu.of) { pc = 0x110f1738; continue; }
  pc = 0x110f1706; continue;
 }
 0x110f1706 => {
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.sf == cpu.of) { pc = 0x110f1719; continue; }
  pc = 0x110f170a; continue;
 }
 0x110f170a => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f1716); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f1719; continue;
 }
 0x110f1719 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110f1726); f_1109dc90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  pc = 0x110f1760; continue;
 }
 0x110f1738 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110f1744); f_110a18f0(cpu);
  { let v: u32 = cpu.r32(0x11196960u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  pc = 0x110f1760; continue;
 }
 0x110f1760 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x2e8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x2ecu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2f0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f1788 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x110f17b0; continue; }
  pc = 0x110f178c; continue;
 }
 0x110f178c => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.sf != cpu.of) { pc = 0x110f17b0; continue; }
  pc = 0x110f1793; continue;
 }
 0x110f1793 => {
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.sf == cpu.of) { pc = 0x110f17a6; continue; }
  pc = 0x110f1797; continue;
 }
 0x110f1797 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f17a3); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f17a6; continue;
 }
 0x110f17a6 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110f17ae); f_1109df30(cpu);
  pc = 0x110f17c1; continue;
 }
 0x110f17b0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110f17bc); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x110f17c1; continue;
 }
 0x110f17c1 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0x304u32.wrapping_add(cpu.ebx), v); }
  if cpu.zf { pc = 0x110f17f6; continue; }
  pc = 0x110f17cb; continue;
 }
 0x110f17cb => {
  { let v: u32 = cpu.eax.wrapping_add(0x80u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x2e8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x2ecu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x2f0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x110f17f6; continue;
 }
 0x110f17f6 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f1800(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f1800); }
 let mut pc: u32 = 0x110f1800;
 loop { match pc {
 0x110f1800 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f1839; continue; }
  pc = 0x110f1815; continue;
 }
 0x110f1815 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f1839; continue; }
  pc = 0x110f181c; continue;
 }
 0x110f181c => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f182f; continue; }
  pc = 0x110f1820; continue;
 }
 0x110f1820 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f182c); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x110f182f; continue;
 }
 0x110f182f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f1837); f_1109db90(cpu);
  pc = 0x110f184e; continue;
 }
 0x110f1839 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f1845); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x110f184e; continue;
 }
 0x110f184e => {
  { let v = cpu.st(0); cpu.wf32(0x300u32.wrapping_add(cpu.ebx), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x308u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f1870(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f1870); }
 let mut pc: u32 = 0x110f1870;
 loop { match pc {
 0x110f1870 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  if cpu.zf { pc = 0x110f18b3; continue; }
  pc = 0x110f1885; continue;
 }
 0x110f1885 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f18b3; continue; }
  pc = 0x110f188c; continue;
 }
 0x110f188c => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f189f; continue; }
  pc = 0x110f1890; continue;
 }
 0x110f1890 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f189c); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x110f189f; continue;
 }
 0x110f189f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f18a7); f_1109db90(cpu);
  { let v = cpu.st(0); cpu.wf32(0x308u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f18b3 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f18bf); f_110a18f0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x308u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f18e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f18e0); }
 let mut pc: u32 = 0x110f18e0;
 loop { match pc {
 0x110f18e0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2ccu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f192f; continue; }
  pc = 0x110f18fb; continue;
 }
 0x110f18fb => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f192f; continue; }
  pc = 0x110f1902; continue;
 }
 0x110f1902 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f1915; continue; }
  pc = 0x110f1906; continue;
 }
 0x110f1906 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f1912); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x110f1915; continue;
 }
 0x110f1915 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f191d); f_1109db90(cpu);
  { let v = cpu.st(0) + cpu.rf32(0x2f0u32.wrapping_add(cpu.edi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x2f0u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f192f => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f193b); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x2f0u32.wrapping_add(cpu.edi)); cpu.set_st(0, v); }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf32(0x2f0u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f1960(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f1960); }
 let mut pc: u32 = 0x110f1960;
 loop { match pc {
 0x110f1960 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2ccu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f199f; continue; }
  pc = 0x110f197b; continue;
 }
 0x110f197b => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f199f; continue; }
  pc = 0x110f1982; continue;
 }
 0x110f1982 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f1995; continue; }
  pc = 0x110f1986; continue;
 }
 0x110f1986 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f1992); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x110f1995; continue;
 }
 0x110f1995 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f199d); f_1109db90(cpu);
  pc = 0x110f19b4; continue;
 }
 0x110f199f => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f19ab); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x110f19b4; continue;
 }
 0x110f19b4 => {
  { let v = cpu.rf32(0x2f0u32.wrapping_add(cpu.edi)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x2f0u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f19d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f19d0); }
 let mut pc: u32 = 0x110f19d0;
 loop { match pc {
 0x110f19d0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2ccu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f1a1f; continue; }
  pc = 0x110f19eb; continue;
 }
 0x110f19eb => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f1a1f; continue; }
  pc = 0x110f19f2; continue;
 }
 0x110f19f2 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f1a05; continue; }
  pc = 0x110f19f6; continue;
 }
 0x110f19f6 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f1a02); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x110f1a05; continue;
 }
 0x110f1a05 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f1a0d); f_1109db90(cpu);
  { let v = cpu.st(0) + cpu.rf32(0x2ecu32.wrapping_add(cpu.edi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x2ecu32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f1a1f => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f1a2b); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x2ecu32.wrapping_add(cpu.edi)); cpu.set_st(0, v); }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf32(0x2ecu32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f1a50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f1a50); }
 let mut pc: u32 = 0x110f1a50;
 loop { match pc {
 0x110f1a50 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2ccu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f1a8f; continue; }
  pc = 0x110f1a6b; continue;
 }
 0x110f1a6b => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f1a8f; continue; }
  pc = 0x110f1a72; continue;
 }
 0x110f1a72 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f1a85; continue; }
  pc = 0x110f1a76; continue;
 }
 0x110f1a76 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f1a82); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x110f1a85; continue;
 }
 0x110f1a85 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f1a8d); f_1109db90(cpu);
  pc = 0x110f1aa4; continue;
 }
 0x110f1a8f => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f1a9b); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x110f1aa4; continue;
 }
 0x110f1aa4 => {
  { let v = cpu.rf32(0x2ecu32.wrapping_add(cpu.edi)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x2ecu32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f1ac0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f1ac0); }
 let mut pc: u32 = 0x110f1ac0;
 loop { match pc {
 0x110f1ac0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2ccu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f1b0f; continue; }
  pc = 0x110f1adb; continue;
 }
 0x110f1adb => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f1b0f; continue; }
  pc = 0x110f1ae2; continue;
 }
 0x110f1ae2 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f1af5; continue; }
  pc = 0x110f1ae6; continue;
 }
 0x110f1ae6 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f1af2); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x110f1af5; continue;
 }
 0x110f1af5 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f1afd); f_1109db90(cpu);
  { let v = cpu.st(0) + cpu.rf32(0x2e8u32.wrapping_add(cpu.edi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x2e8u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f1b0f => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f1b1b); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x2e8u32.wrapping_add(cpu.edi)); cpu.set_st(0, v); }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf32(0x2e8u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f1b40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f1b40); }
 let mut pc: u32 = 0x110f1b40;
 loop { match pc {
 0x110f1b40 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2ccu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f1b7f; continue; }
  pc = 0x110f1b5b; continue;
 }
 0x110f1b5b => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f1b7f; continue; }
  pc = 0x110f1b62; continue;
 }
 0x110f1b62 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f1b75; continue; }
  pc = 0x110f1b66; continue;
 }
 0x110f1b66 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f1b72); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x110f1b75; continue;
 }
 0x110f1b75 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f1b7d); f_1109db90(cpu);
  pc = 0x110f1b94; continue;
 }
 0x110f1b7f => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f1b8b); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x110f1b94; continue;
 }
 0x110f1b94 => {
  { let v = cpu.rf32(0x2e8u32.wrapping_add(cpu.edi)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x2e8u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f1bb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f1bb0); }
 let mut pc: u32 = 0x110f1bb0;
 loop { match pc {
 0x110f1bb0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x24u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x2f4u32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2ccu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x2dcu32.wrapping_add(cpu.edi); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) + cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) + cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0) + cpu.rf32(0x2cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v = cpu.st(0); cpu.wf32(0x2cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0) * cpu.rf64(0x11153238u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { cpu.c2 = false; let v = cpu.st(0).sin(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x112ce580u32, v); cpu.fpop(); }
  { cpu.c2 = false; let v = cpu.st(0).cos(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x112ce584u32, v); cpu.fpop(); }
  { let v = cpu.st(0) * cpu.rf64(0x11153238u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { cpu.c2 = false; let v = cpu.st(0).sin(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x112ce588u32, v); cpu.fpop(); }
  { cpu.c2 = false; let v = cpu.st(0).cos(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x112ce58cu32, v); cpu.fpop(); }
  { let v = cpu.rf32(0x2cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf64(0x11153238u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { cpu.c2 = false; let v = cpu.st(0).sin(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x112ce590u32, v); cpu.fpop(); }
  { cpu.c2 = false; let v = cpu.st(0).cos(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x112ce594u32, v); cpu.fpop(); }
  if cpu.zf { pc = 0x110f1cab; continue; }
  pc = 0x110f1c7f; continue;
 }
 0x110f1c7f => {
  { let v = cpu.rf32(0x112ce58cu32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x112ce584u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x112ce58cu32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x112ce580u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x112ce588u32); cpu.fpush(v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x110f1cab; continue;
 }
 0x110f1cab => {
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f1cda; continue; }
  pc = 0x110f1cb6; continue;
 }
 0x110f1cb6 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f1cda; continue; }
  pc = 0x110f1cbd; continue;
 }
 0x110f1cbd => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f1cd0; continue; }
  pc = 0x110f1cc1; continue;
 }
 0x110f1cc1 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f1ccd); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f1cd0; continue;
 }
 0x110f1cd0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f1cd8); f_1109db90(cpu);
  pc = 0x110f1cef; continue;
 }
 0x110f1cda => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f1ce6); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x110f1cef; continue;
 }
 0x110f1cef => {
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x24u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x28u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0) * cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x2e8u32.wrapping_add(cpu.edi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x2e8u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v = cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x2ecu32.wrapping_add(cpu.edi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x2ecu32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v = cpu.st(0) + cpu.rf32(0x2f0u32.wrapping_add(cpu.edi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x2f0u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x24u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f1d40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f1d40); }
 let mut pc: u32 = 0x110f1d40;
 loop { match pc {
 0x110f1d40 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x24u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x2f4u32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2ccu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x2dcu32.wrapping_add(cpu.edi); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) + cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) + cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0) + cpu.rf32(0x2cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v = cpu.st(0); cpu.wf32(0x2cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0) * cpu.rf64(0x11153238u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { cpu.c2 = false; let v = cpu.st(0).sin(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x112ce580u32, v); cpu.fpop(); }
  { cpu.c2 = false; let v = cpu.st(0).cos(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x112ce584u32, v); cpu.fpop(); }
  { let v = cpu.st(0) * cpu.rf64(0x11153238u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { cpu.c2 = false; let v = cpu.st(0).sin(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x112ce588u32, v); cpu.fpop(); }
  { cpu.c2 = false; let v = cpu.st(0).cos(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x112ce58cu32, v); cpu.fpop(); }
  { let v = cpu.rf32(0x2cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf64(0x11153238u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { cpu.c2 = false; let v = cpu.st(0).sin(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x112ce590u32, v); cpu.fpop(); }
  { cpu.c2 = false; let v = cpu.st(0).cos(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x112ce594u32, v); cpu.fpop(); }
  if cpu.zf { pc = 0x110f1e3b; continue; }
  pc = 0x110f1e0f; continue;
 }
 0x110f1e0f => {
  { let v = cpu.rf32(0x112ce58cu32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x112ce584u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x112ce58cu32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x112ce580u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x112ce588u32); cpu.fpush(v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x110f1e3b; continue;
 }
 0x110f1e3b => {
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f1e6a; continue; }
  pc = 0x110f1e46; continue;
 }
 0x110f1e46 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f1e6a; continue; }
  pc = 0x110f1e4d; continue;
 }
 0x110f1e4d => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f1e60; continue; }
  pc = 0x110f1e51; continue;
 }
 0x110f1e51 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f1e5d); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f1e60; continue;
 }
 0x110f1e60 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f1e68); f_1109db90(cpu);
  pc = 0x110f1e7f; continue;
 }
 0x110f1e6a => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f1e76); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x110f1e7f; continue;
 }
 0x110f1e7f => {
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x24u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x28u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0) * cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x2e8u32.wrapping_add(cpu.edi)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x2e8u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v = cpu.rf32(0x2ecu32.wrapping_add(cpu.edi)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x2ecu32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v = cpu.rf32(0x2f0u32.wrapping_add(cpu.edi)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x2f0u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x24u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f1ed0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f1ed0); }
 let mut pc: u32 = 0x110f1ed0;
 loop { match pc {
 0x110f1ed0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x24u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x2f4u32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2ccu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x2dcu32.wrapping_add(cpu.edi); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) + cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) + cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0) + cpu.rf32(0x2cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v = cpu.st(0); cpu.wf32(0x2cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0) * cpu.rf64(0x11153238u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { cpu.c2 = false; let v = cpu.st(0).sin(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x112ce580u32, v); cpu.fpop(); }
  { cpu.c2 = false; let v = cpu.st(0).cos(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x112ce584u32, v); cpu.fpop(); }
  { let v = cpu.st(0) * cpu.rf64(0x11153238u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { cpu.c2 = false; let v = cpu.st(0).sin(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x112ce588u32, v); cpu.fpop(); }
  { cpu.c2 = false; let v = cpu.st(0).cos(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x112ce58cu32, v); cpu.fpop(); }
  { let v = cpu.rf32(0x2cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf64(0x11153238u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { cpu.c2 = false; let v = cpu.st(0).sin(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x112ce590u32, v); cpu.fpop(); }
  { cpu.c2 = false; let v = cpu.st(0).cos(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x112ce594u32, v); cpu.fpop(); }
  if cpu.zf { pc = 0x110f1fed; continue; }
  pc = 0x110f1f9f; continue;
 }
 0x110f1f9f => {
  { let v = cpu.rf32(0x112ce590u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x112ce588u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x112ce584u32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x112ce594u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x112ce580u32); cpu.set_st(0, v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0) * cpu.rf32(0x112ce580u32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x112ce594u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x112ce584u32); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x112ce590u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x112ce58cu32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x110f1fed; continue;
 }
 0x110f1fed => {
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f201c; continue; }
  pc = 0x110f1ff8; continue;
 }
 0x110f1ff8 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f201c; continue; }
  pc = 0x110f1fff; continue;
 }
 0x110f1fff => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f2012; continue; }
  pc = 0x110f2003; continue;
 }
 0x110f2003 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f200f); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f2012; continue;
 }
 0x110f2012 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f201a); f_1109db90(cpu);
  pc = 0x110f2031; continue;
 }
 0x110f201c => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f2028); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x110f2031; continue;
 }
 0x110f2031 => {
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x24u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x28u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0) * cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x2e8u32.wrapping_add(cpu.edi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x2e8u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v = cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x2ecu32.wrapping_add(cpu.edi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x2ecu32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v = cpu.st(0) + cpu.rf32(0x2f0u32.wrapping_add(cpu.edi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x2f0u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x24u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f2080(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f2080); }
 let mut pc: u32 = 0x110f2080;
 loop { match pc {
 0x110f2080 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x24u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x2f4u32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2ccu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x2dcu32.wrapping_add(cpu.edi); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) + cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) + cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0) + cpu.rf32(0x2cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v = cpu.st(0); cpu.wf32(0x2cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0) * cpu.rf64(0x11153238u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { cpu.c2 = false; let v = cpu.st(0).sin(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x112ce580u32, v); cpu.fpop(); }
  { cpu.c2 = false; let v = cpu.st(0).cos(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x112ce584u32, v); cpu.fpop(); }
  { let v = cpu.st(0) * cpu.rf64(0x11153238u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { cpu.c2 = false; let v = cpu.st(0).sin(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x112ce588u32, v); cpu.fpop(); }
  { cpu.c2 = false; let v = cpu.st(0).cos(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x112ce58cu32, v); cpu.fpop(); }
  { let v = cpu.rf32(0x2cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf64(0x11153238u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { cpu.c2 = false; let v = cpu.st(0).sin(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x112ce590u32, v); cpu.fpop(); }
  { cpu.c2 = false; let v = cpu.st(0).cos(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x112ce594u32, v); cpu.fpop(); }
  if cpu.zf { pc = 0x110f219d; continue; }
  pc = 0x110f214f; continue;
 }
 0x110f214f => {
  { let v = cpu.rf32(0x112ce590u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x112ce588u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x112ce584u32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x112ce594u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x112ce580u32); cpu.set_st(0, v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0) * cpu.rf32(0x112ce580u32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x112ce594u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x112ce584u32); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x112ce590u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x112ce58cu32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x110f219d; continue;
 }
 0x110f219d => {
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f21cc; continue; }
  pc = 0x110f21a8; continue;
 }
 0x110f21a8 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f21cc; continue; }
  pc = 0x110f21af; continue;
 }
 0x110f21af => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f21c2; continue; }
  pc = 0x110f21b3; continue;
 }
 0x110f21b3 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f21bf); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f21c2; continue;
 }
 0x110f21c2 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f21ca); f_1109db90(cpu);
  pc = 0x110f21e1; continue;
 }
 0x110f21cc => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f21d8); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x110f21e1; continue;
 }
 0x110f21e1 => {
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x24u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x28u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0) * cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x2e8u32.wrapping_add(cpu.edi)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x2e8u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v = cpu.rf32(0x2ecu32.wrapping_add(cpu.edi)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x2ecu32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v = cpu.rf32(0x2f0u32.wrapping_add(cpu.edi)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x2f0u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x24u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f2240(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f2240); }
 let mut pc: u32 = 0x110f2240;
 loop { match pc {
 0x110f2240 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2ccu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f227f; continue; }
  pc = 0x110f225b; continue;
 }
 0x110f225b => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f227f; continue; }
  pc = 0x110f2262; continue;
 }
 0x110f2262 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f2275; continue; }
  pc = 0x110f2266; continue;
 }
 0x110f2266 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f2272); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f2275; continue;
 }
 0x110f2275 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f227d); f_1109db90(cpu);
  pc = 0x110f2294; continue;
 }
 0x110f227f => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f228b); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x110f2294; continue;
 }
 0x110f2294 => {
  { let v = cpu.st(0); cpu.wf32(0x2dcu32.wrapping_add(cpu.edi), v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x13cu32.wrapping_add(cpu.edi)); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x110f22b9; continue; }
  pc = 0x110f22a7; continue;
 }
 0x110f22a7 => {
  { let v = cpu.st(0) - cpu.rf32(0x11153218u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x2dcu32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f22b9 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f22d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f22d0); }
 let mut pc: u32 = 0x110f22d0;
 loop { match pc {
 0x110f22d0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2ccu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f230f; continue; }
  pc = 0x110f22eb; continue;
 }
 0x110f22eb => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f230f; continue; }
  pc = 0x110f22f2; continue;
 }
 0x110f22f2 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f2305; continue; }
  pc = 0x110f22f6; continue;
 }
 0x110f22f6 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f2302); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f2305; continue;
 }
 0x110f2305 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f230d); f_1109db90(cpu);
  pc = 0x110f2324; continue;
 }
 0x110f230f => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f231b); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x110f2324; continue;
 }
 0x110f2324 => {
  { let v = cpu.st(0); cpu.wf32(0x2e0u32.wrapping_add(cpu.edi), v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x140u32.wrapping_add(cpu.edi)); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x110f2349; continue; }
  pc = 0x110f2337; continue;
 }
 0x110f2337 => {
  { let v = cpu.st(0) - cpu.rf32(0x11153218u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x2e0u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f2349 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f2360(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f2360); }
 let mut pc: u32 = 0x110f2360;
 loop { match pc {
 0x110f2360 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2ccu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f239f; continue; }
  pc = 0x110f237b; continue;
 }
 0x110f237b => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f239f; continue; }
  pc = 0x110f2382; continue;
 }
 0x110f2382 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f2395; continue; }
  pc = 0x110f2386; continue;
 }
 0x110f2386 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f2392); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f2395; continue;
 }
 0x110f2395 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f239d); f_1109db90(cpu);
  pc = 0x110f23b4; continue;
 }
 0x110f239f => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f23ab); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x110f23b4; continue;
 }
 0x110f23b4 => {
  { let v = cpu.st(0); cpu.wf32(0x2e4u32.wrapping_add(cpu.edi), v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x144u32.wrapping_add(cpu.edi)); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x110f23d9; continue; }
  pc = 0x110f23c7; continue;
 }
 0x110f23c7 => {
  { let v = cpu.st(0) - cpu.rf32(0x11153218u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x2e4u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f23d9 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f23f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f23f0); }
 let mut pc: u32 = 0x110f23f0;
 loop { match pc {
 0x110f23f0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2ccu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f2432; continue; }
  pc = 0x110f240c; continue;
 }
 0x110f240c => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f2432; continue; }
  pc = 0x110f2413; continue;
 }
 0x110f2413 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f2426; continue; }
  pc = 0x110f2417; continue;
 }
 0x110f2417 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f2423); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f2426; continue;
 }
 0x110f2426 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f242e); f_1109daa0(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x110f2443; continue;
 }
 0x110f2432 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f243e); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x110f2443; continue;
 }
 0x110f2443 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f2477; continue; }
  pc = 0x110f244f; continue;
 }
 0x110f244f => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f2477; continue; }
  pc = 0x110f2456; continue;
 }
 0x110f2456 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f246a; continue; }
  pc = 0x110f245a; continue;
 }
 0x110f245a => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f2467); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f246a; continue;
 }
 0x110f246a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x24u32); cpu.ecx = v; }
  cpu.push(0x110f2475); f_1109db90(cpu);
  pc = 0x110f248c; continue;
 }
 0x110f2477 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f2483); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x110f248c; continue;
 }
 0x110f248c => {
  { let v = cpu.st(0); cpu.wf32(0x2dcu32.wrapping_add(cpu.ebp).wrapping_add(cpu.ebx.wrapping_mul(4)), v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x13cu32.wrapping_add(cpu.ebp).wrapping_add(cpu.ebx.wrapping_mul(4))); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x110f24b5; continue; }
  pc = 0x110f24a1; continue;
 }
 0x110f24a1 => {
  { let v = cpu.st(0) - cpu.rf32(0x11153218u32); cpu.set_st(0, v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v = cpu.st(0); cpu.wf32(0x2dcu32.wrapping_add(cpu.ebp).wrapping_add(cpu.ebx.wrapping_mul(4)), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f24b5 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f24c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f24c0); }
 let mut pc: u32 = 0x110f24c0;
 loop { match pc {
 0x110f24c0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2ccu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f24ff; continue; }
  pc = 0x110f24db; continue;
 }
 0x110f24db => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f24ff; continue; }
  pc = 0x110f24e2; continue;
 }
 0x110f24e2 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f24f5; continue; }
  pc = 0x110f24e6; continue;
 }
 0x110f24e6 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f24f2); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f24f5; continue;
 }
 0x110f24f5 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f24fd); f_1109db90(cpu);
  pc = 0x110f2514; continue;
 }
 0x110f24ff => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f250b); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x110f2514; continue;
 }
 0x110f2514 => {
  { let v = cpu.st(0); cpu.wf32(0x2dcu32.wrapping_add(cpu.edi), v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x13cu32.wrapping_add(cpu.edi)); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x110f2539; continue; }
  pc = 0x110f2527; continue;
 }
 0x110f2527 => {
  { let v = cpu.st(0) + cpu.rf32(0x11153218u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x2dcu32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f2539 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f2550(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f2550); }
 let mut pc: u32 = 0x110f2550;
 loop { match pc {
 0x110f2550 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2ccu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f258f; continue; }
  pc = 0x110f256b; continue;
 }
 0x110f256b => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f258f; continue; }
  pc = 0x110f2572; continue;
 }
 0x110f2572 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f2585; continue; }
  pc = 0x110f2576; continue;
 }
 0x110f2576 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f2582); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f2585; continue;
 }
 0x110f2585 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f258d); f_1109db90(cpu);
  pc = 0x110f25a4; continue;
 }
 0x110f258f => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f259b); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x110f25a4; continue;
 }
 0x110f25a4 => {
  { let v = cpu.st(0); cpu.wf32(0x2e0u32.wrapping_add(cpu.edi), v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x140u32.wrapping_add(cpu.edi)); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x110f25c9; continue; }
  pc = 0x110f25b7; continue;
 }
 0x110f25b7 => {
  { let v = cpu.st(0) + cpu.rf32(0x11153218u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x2e0u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f25c9 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f25e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f25e0); }
 let mut pc: u32 = 0x110f25e0;
 loop { match pc {
 0x110f25e0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2ccu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f261f; continue; }
  pc = 0x110f25fb; continue;
 }
 0x110f25fb => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f261f; continue; }
  pc = 0x110f2602; continue;
 }
 0x110f2602 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f2615; continue; }
  pc = 0x110f2606; continue;
 }
 0x110f2606 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f2612); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f2615; continue;
 }
 0x110f2615 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f261d); f_1109db90(cpu);
  pc = 0x110f2634; continue;
 }
 0x110f261f => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f262b); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x110f2634; continue;
 }
 0x110f2634 => {
  { let v = cpu.st(0); cpu.wf32(0x2e4u32.wrapping_add(cpu.edi), v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x144u32.wrapping_add(cpu.edi)); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x110f2659; continue; }
  pc = 0x110f2647; continue;
 }
 0x110f2647 => {
  { let v = cpu.st(0) + cpu.rf32(0x11153218u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x2e4u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f2659 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f2670(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f2670); }
 let mut pc: u32 = 0x110f2670;
 loop { match pc {
 0x110f2670 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2ccu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f26b2; continue; }
  pc = 0x110f268c; continue;
 }
 0x110f268c => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f26b2; continue; }
  pc = 0x110f2693; continue;
 }
 0x110f2693 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f26a6; continue; }
  pc = 0x110f2697; continue;
 }
 0x110f2697 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f26a3); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f26a6; continue;
 }
 0x110f26a6 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f26ae); f_1109daa0(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x110f26c3; continue;
 }
 0x110f26b2 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f26be); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x110f26c3; continue;
 }
 0x110f26c3 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f26f7; continue; }
  pc = 0x110f26cf; continue;
 }
 0x110f26cf => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f26f7; continue; }
  pc = 0x110f26d6; continue;
 }
 0x110f26d6 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f26ea; continue; }
  pc = 0x110f26da; continue;
 }
 0x110f26da => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f26e7); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f26ea; continue;
 }
 0x110f26ea => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x24u32); cpu.ecx = v; }
  cpu.push(0x110f26f5); f_1109db90(cpu);
  pc = 0x110f270c; continue;
 }
 0x110f26f7 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f2703); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x110f270c; continue;
 }
 0x110f270c => {
  { let v = cpu.st(0); cpu.wf32(0x2dcu32.wrapping_add(cpu.ebp).wrapping_add(cpu.ebx.wrapping_mul(4)), v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x13cu32.wrapping_add(cpu.ebp).wrapping_add(cpu.ebx.wrapping_mul(4))); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x110f2735; continue; }
  pc = 0x110f2721; continue;
 }
 0x110f2721 => {
  { let v = cpu.st(0) + cpu.rf32(0x11153218u32); cpu.set_st(0, v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v = cpu.st(0); cpu.wf32(0x2dcu32.wrapping_add(cpu.ebp).wrapping_add(cpu.ebx.wrapping_mul(4)), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f2735 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f2740(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f2740); }
 let mut pc: u32 = 0x110f2740;
 loop { match pc {
 0x110f2740 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x2ccu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x110f278a; continue; }
  pc = 0x110f275c; continue;
 }
 0x110f275c => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.edx); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  if (cpu.sf != cpu.of) { pc = 0x110f278a; continue; }
  pc = 0x110f2765; continue;
 }
 0x110f2765 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110f2771); f_110288a0(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110f2778); f_1109dc90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  pc = 0x110f27b2; continue;
 }
 0x110f278a => {
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110f2796); f_110a18f0(cpu);
  { let v: u32 = cpu.r32(0x11196960u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  pc = 0x110f27b2; continue;
 }
 0x110f27b2 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x2dcu32.wrapping_add(cpu.esi), v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x13cu32.wrapping_add(cpu.esi)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x110f27e1; continue; }
  pc = 0x110f27d1; continue;
 }
 0x110f27d1 => {
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x11153218u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x2dcu32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  pc = 0x110f27e1; continue;
 }
 0x110f27e1 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x2e0u32.wrapping_add(cpu.esi), v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x140u32.wrapping_add(cpu.esi)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x110f280c; continue; }
  pc = 0x110f27fc; continue;
 }
 0x110f27fc => {
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x11153218u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x2e0u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  pc = 0x110f280c; continue;
 }
 0x110f280c => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x2e4u32.wrapping_add(cpu.esi), v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x144u32.wrapping_add(cpu.esi)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x110f2837; continue; }
  pc = 0x110f2827; continue;
 }
 0x110f2827 => {
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x11153218u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x2e4u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  pc = 0x110f2837; continue;
 }
 0x110f2837 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f2840(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f2840); }
 let mut pc: u32 = 0x110f2840;
 loop { match pc {
 0x110f2840 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x2ccu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x110f288a; continue; }
  pc = 0x110f285c; continue;
 }
 0x110f285c => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.edx); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  if (cpu.sf != cpu.of) { pc = 0x110f288a; continue; }
  pc = 0x110f2865; continue;
 }
 0x110f2865 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110f2871); f_110288a0(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110f2878); f_1109dc90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  pc = 0x110f28b2; continue;
 }
 0x110f288a => {
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110f2896); f_110a18f0(cpu);
  { let v: u32 = cpu.r32(0x11196960u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  pc = 0x110f28b2; continue;
 }
 0x110f28b2 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x2dcu32.wrapping_add(cpu.esi), v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x13cu32.wrapping_add(cpu.esi)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x110f28e1; continue; }
  pc = 0x110f28d1; continue;
 }
 0x110f28d1 => {
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x11153218u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x2dcu32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  pc = 0x110f28e1; continue;
 }
 0x110f28e1 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x2e0u32.wrapping_add(cpu.esi), v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x140u32.wrapping_add(cpu.esi)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x110f290c; continue; }
  pc = 0x110f28fc; continue;
 }
 0x110f28fc => {
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x11153218u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x2e0u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  pc = 0x110f290c; continue;
 }
 0x110f290c => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x2e4u32.wrapping_add(cpu.esi), v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x144u32.wrapping_add(cpu.esi)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x110f2937; continue; }
  pc = 0x110f2927; continue;
 }
 0x110f2927 => {
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x11153218u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x2e4u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  pc = 0x110f2937; continue;
 }
 0x110f2937 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f2940(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f2940); }
 let mut pc: u32 = 0x110f2940;
 loop { match pc {
 0x110f2940 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2ccu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f2997; continue; }
  pc = 0x110f295e; continue;
 }
 0x110f295e => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f2997; continue; }
  pc = 0x110f2965; continue;
 }
 0x110f2965 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f2978; continue; }
  pc = 0x110f2969; continue;
 }
 0x110f2969 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f2975); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f2978; continue;
 }
 0x110f2978 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110f2985); f_1109dc90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  pc = 0x110f29bf; continue;
 }
 0x110f2997 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f29a3); f_110a18f0(cpu);
  { let v: u32 = cpu.r32(0x11196960u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x110f29bf; continue;
 }
 0x110f29bf => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x2dcu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x2e0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x2e4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f29f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f29f0); }
 let mut pc: u32 = 0x110f29f0;
 loop { match pc {
 0x110f29f0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2ccu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f2a2f; continue; }
  pc = 0x110f2a0b; continue;
 }
 0x110f2a0b => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f2a2f; continue; }
  pc = 0x110f2a12; continue;
 }
 0x110f2a12 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f2a25; continue; }
  pc = 0x110f2a16; continue;
 }
 0x110f2a16 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f2a22); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x110f2a25; continue;
 }
 0x110f2a25 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f2a2d); f_1109db90(cpu);
  pc = 0x110f2a44; continue;
 }
 0x110f2a2f => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f2a3b); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x110f2a44; continue;
 }
 0x110f2a44 => {
  { let v = cpu.rf32(0x13cu32.wrapping_add(cpu.edi)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x2dcu32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f2a60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f2a60); }
 let mut pc: u32 = 0x110f2a60;
 loop { match pc {
 0x110f2a60 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2ccu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f2a9f; continue; }
  pc = 0x110f2a7b; continue;
 }
 0x110f2a7b => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f2a9f; continue; }
  pc = 0x110f2a82; continue;
 }
 0x110f2a82 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f2a95; continue; }
  pc = 0x110f2a86; continue;
 }
 0x110f2a86 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f2a92); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x110f2a95; continue;
 }
 0x110f2a95 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f2a9d); f_1109db90(cpu);
  pc = 0x110f2ab4; continue;
 }
 0x110f2a9f => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f2aab); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x110f2ab4; continue;
 }
 0x110f2ab4 => {
  { let v = cpu.rf32(0x140u32.wrapping_add(cpu.edi)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x2e0u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f2ad0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f2ad0); }
 let mut pc: u32 = 0x110f2ad0;
 loop { match pc {
 0x110f2ad0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2ccu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f2b0f; continue; }
  pc = 0x110f2aeb; continue;
 }
 0x110f2aeb => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f2b0f; continue; }
  pc = 0x110f2af2; continue;
 }
 0x110f2af2 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f2b05; continue; }
  pc = 0x110f2af6; continue;
 }
 0x110f2af6 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f2b02); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x110f2b05; continue;
 }
 0x110f2b05 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f2b0d); f_1109db90(cpu);
  pc = 0x110f2b24; continue;
 }
 0x110f2b0f => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f2b1b); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x110f2b24; continue;
 }
 0x110f2b24 => {
  { let v = cpu.rf32(0x144u32.wrapping_add(cpu.edi)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x2e4u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f2b40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f2b40); }
 let mut pc: u32 = 0x110f2b40;
 loop { match pc {
 0x110f2b40 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2ccu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f2b82; continue; }
  pc = 0x110f2b5c; continue;
 }
 0x110f2b5c => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f2b82; continue; }
  pc = 0x110f2b63; continue;
 }
 0x110f2b63 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f2b76; continue; }
  pc = 0x110f2b67; continue;
 }
 0x110f2b67 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f2b73); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f2b76; continue;
 }
 0x110f2b76 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f2b7e); f_1109daa0(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x110f2b93; continue;
 }
 0x110f2b82 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f2b8e); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x110f2b93; continue;
 }
 0x110f2b93 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f2bc7; continue; }
  pc = 0x110f2b9f; continue;
 }
 0x110f2b9f => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f2bc7; continue; }
  pc = 0x110f2ba6; continue;
 }
 0x110f2ba6 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f2bba; continue; }
  pc = 0x110f2baa; continue;
 }
 0x110f2baa => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f2bb7); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f2bba; continue;
 }
 0x110f2bba => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.add32(cpu.ecx, 0x24u32); cpu.ecx = v; }
  cpu.push(0x110f2bc5); f_1109db90(cpu);
  pc = 0x110f2bdc; continue;
 }
 0x110f2bc7 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f2bd3); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x110f2bdc; continue;
 }
 0x110f2bdc => {
  { let v = cpu.rf32(0x13cu32.wrapping_add(cpu.ebp).wrapping_add(cpu.ebx.wrapping_mul(4))); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.st(1); cpu.set_st(0, v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v = cpu.st(0); cpu.wf32(0x2dcu32.wrapping_add(cpu.ebp).wrapping_add(cpu.ebx.wrapping_mul(4)), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f2c00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f2c00); }
 let mut pc: u32 = 0x110f2c00;
 loop { match pc {
 0x110f2c00 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2ccu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f2c4f; continue; }
  pc = 0x110f2c1b; continue;
 }
 0x110f2c1b => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f2c4f; continue; }
  pc = 0x110f2c22; continue;
 }
 0x110f2c22 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f2c35; continue; }
  pc = 0x110f2c26; continue;
 }
 0x110f2c26 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f2c32); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x110f2c35; continue;
 }
 0x110f2c35 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f2c3d); f_1109db90(cpu);
  { let v = cpu.st(0) + cpu.rf32(0x13cu32.wrapping_add(cpu.edi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x2dcu32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f2c4f => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f2c5b); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x13cu32.wrapping_add(cpu.edi)); cpu.set_st(0, v); }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf32(0x2dcu32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f2c80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f2c80); }
 let mut pc: u32 = 0x110f2c80;
 loop { match pc {
 0x110f2c80 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2ccu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f2ccf; continue; }
  pc = 0x110f2c9b; continue;
 }
 0x110f2c9b => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f2ccf; continue; }
  pc = 0x110f2ca2; continue;
 }
 0x110f2ca2 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f2cb5; continue; }
  pc = 0x110f2ca6; continue;
 }
 0x110f2ca6 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f2cb2); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x110f2cb5; continue;
 }
 0x110f2cb5 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f2cbd); f_1109db90(cpu);
  { let v = cpu.st(0) + cpu.rf32(0x140u32.wrapping_add(cpu.edi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x2e0u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f2ccf => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f2cdb); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x140u32.wrapping_add(cpu.edi)); cpu.set_st(0, v); }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf32(0x2e0u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f2d00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f2d00); }
 let mut pc: u32 = 0x110f2d00;
 loop { match pc {
 0x110f2d00 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2ccu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f2d4f; continue; }
  pc = 0x110f2d1b; continue;
 }
 0x110f2d1b => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f2d4f; continue; }
  pc = 0x110f2d22; continue;
 }
 0x110f2d22 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f2d35; continue; }
  pc = 0x110f2d26; continue;
 }
 0x110f2d26 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f2d32); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x110f2d35; continue;
 }
 0x110f2d35 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f2d3d); f_1109db90(cpu);
  { let v = cpu.st(0) + cpu.rf32(0x144u32.wrapping_add(cpu.edi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x2e4u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f2d4f => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f2d5b); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x144u32.wrapping_add(cpu.edi)); cpu.set_st(0, v); }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf32(0x2e4u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f2d80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f2d80); }
 let mut pc: u32 = 0x110f2d80;
 loop { match pc {
 0x110f2d80 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2ccu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f2dc2; continue; }
  pc = 0x110f2d9c; continue;
 }
 0x110f2d9c => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f2dc2; continue; }
  pc = 0x110f2da3; continue;
 }
 0x110f2da3 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f2db6; continue; }
  pc = 0x110f2da7; continue;
 }
 0x110f2da7 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f2db3); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f2db6; continue;
 }
 0x110f2db6 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f2dbe); f_1109daa0(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x110f2dd3; continue;
 }
 0x110f2dc2 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f2dce); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x110f2dd3; continue;
 }
 0x110f2dd3 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f2e07; continue; }
  pc = 0x110f2ddf; continue;
 }
 0x110f2ddf => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f2e07; continue; }
  pc = 0x110f2de6; continue;
 }
 0x110f2de6 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f2dfa; continue; }
  pc = 0x110f2dea; continue;
 }
 0x110f2dea => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f2df7); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f2dfa; continue;
 }
 0x110f2dfa => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.add32(cpu.ecx, 0x24u32); cpu.ecx = v; }
  cpu.push(0x110f2e05); f_1109db90(cpu);
  pc = 0x110f2e1c; continue;
 }
 0x110f2e07 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f2e13); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x110f2e1c; continue;
 }
 0x110f2e1c => {
  { let v = cpu.st(0) + cpu.rf32(0x13cu32.wrapping_add(cpu.ebp).wrapping_add(cpu.ebx.wrapping_mul(4))); cpu.set_st(0, v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v = cpu.st(0); cpu.wf32(0x2dcu32.wrapping_add(cpu.ebp).wrapping_add(cpu.ebx.wrapping_mul(4)), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f2e40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f2e40); }
 let mut pc: u32 = 0x110f2e40;
 loop { match pc {
 0x110f2e40 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  if cpu.zf { pc = 0x110f2e80; continue; }
  pc = 0x110f2e55; continue;
 }
 0x110f2e55 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f2e80; continue; }
  pc = 0x110f2e5c; continue;
 }
 0x110f2e5c => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f2e6f; continue; }
  pc = 0x110f2e60; continue;
 }
 0x110f2e60 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f2e6c); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x110f2e6f; continue;
 }
 0x110f2e6f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f2e77); f_1109db90(cpu);
  { let v = cpu.st(0); cpu.wf32(0x74u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f2e80 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f2e8c); f_110a18f0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x74u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f2ea0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f2ea0); }
 let mut pc: u32 = 0x110f2ea0;
 loop { match pc {
 0x110f2ea0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  if cpu.zf { pc = 0x110f2ee0; continue; }
  pc = 0x110f2eb5; continue;
 }
 0x110f2eb5 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f2ee0; continue; }
  pc = 0x110f2ebc; continue;
 }
 0x110f2ebc => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f2ecf; continue; }
  pc = 0x110f2ec0; continue;
 }
 0x110f2ec0 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f2ecc); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x110f2ecf; continue;
 }
 0x110f2ecf => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f2ed7); f_1109db90(cpu);
  { let v = cpu.st(0); cpu.wf32(0x78u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f2ee0 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f2eec); f_110a18f0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x78u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f2f00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f2f00); }
 let mut pc: u32 = 0x110f2f00;
 loop { match pc {
 0x110f2f00 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  if cpu.zf { pc = 0x110f2f40; continue; }
  pc = 0x110f2f15; continue;
 }
 0x110f2f15 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f2f40; continue; }
  pc = 0x110f2f1c; continue;
 }
 0x110f2f1c => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f2f2f; continue; }
  pc = 0x110f2f20; continue;
 }
 0x110f2f20 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f2f2c); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x110f2f2f; continue;
 }
 0x110f2f2f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f2f37); f_1109db90(cpu);
  { let v = cpu.st(0); cpu.wf32(0x7cu32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f2f40 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f2f4c); f_110a18f0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x7cu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f2f60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f2f60); }
 let mut pc: u32 = 0x110f2f60;
 loop { match pc {
 0x110f2f60 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.ebp; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x2acu32.wrapping_add(cpu.ebp); cpu.ebx = v; }
  if !cpu.zf { pc = 0x110f2f99; continue; }
  pc = 0x110f2f7a; continue;
 }
 0x110f2f7a => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f2f84); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x110f305f; continue;
 }
 0x110f2f99 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110f2fb5; continue; }
  pc = 0x110f2f9f; continue;
 }
 0x110f2f9f => {
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  pc = 0x110f302b; continue;
 }
 0x110f2fb5 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x1118fd24u32); }
  if cpu.zf { pc = 0x110f305f; continue; }
  pc = 0x110f2fc1; continue;
 }
 0x110f2fc1 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f2fc8); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1118fd24u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x110f3015; continue; }
  pc = 0x110f2fd3; continue;
 }
 0x110f2fd3 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0x1118fd24u32); }
  if cpu.cf { pc = 0x110f3015; continue; }
  pc = 0x110f2fe0; continue;
 }
 0x110f2fe0 => {
  { let v: u8 = cpu.r8(0x1118fd24u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = 0x1118fd24u32; cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x110f3006; continue; }
  pc = 0x110f2ff3; continue;
 }
 0x110f2ff3 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x1118fd24u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110f2ff3; continue; }
  pc = 0x110f3006; continue;
 }
 0x110f3006 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)).wrapping_sub(cpu.esi); cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x110f305f; continue;
 }
 0x110f3015 => {
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x110f302b; continue;
 }
 0x110f302b => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f3032); f_11116d20(cpu);
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  pc = 0x110f305f; continue;
 }
 0x110f305f => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f3095; continue; }
  pc = 0x110f306a; continue;
 }
 0x110f306a => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f3095; continue; }
  pc = 0x110f3076; continue;
 }
 0x110f3076 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f3089; continue; }
  pc = 0x110f307a; continue;
 }
 0x110f307a => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f3086); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f3089; continue;
 }
 0x110f3089 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f3091); f_1109d800(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x110f30aa; continue;
 }
 0x110f3095 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f30a2); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.esi = v; }
  pc = 0x110f30aa; continue;
 }
 0x110f30aa => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110f30b1); f_110a1850(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x24cu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x110f30bd); f_11006e90(cpu);
  { let v: u32 = cpu.r32(0x258u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x110f30e8; continue; }
  pc = 0x110f30c7; continue;
 }
 0x110f30c7 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110f30cd); f_110e8560(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110f30e8; continue; }
  pc = 0x110f30d1; continue;
 }
 0x110f30d1 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1118202cu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f30dd); f_110a18f0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f30e8 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x264u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110f30fe; continue; }
  pc = 0x110f30f5; continue;
 }
 0x110f30f5 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x110f30fe); f_110768b0(cpu);
  pc = 0x110f30fe; continue;
 }
 0x110f30fe => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x110f3120; continue; }
  pc = 0x110f3102; continue;
 }
 0x110f3102 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f310c); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f3120 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110f317c; continue; }
  pc = 0x110f3126; continue;
 }
 0x110f3126 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x110f31bc; continue; }
  pc = 0x110f312e; continue;
 }
 0x110f312e => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f3135); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x110f317c; continue; }
  pc = 0x110f313d; continue;
 }
 0x110f313d => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.esi, cpu.edx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x110f317c; continue; }
  pc = 0x110f3146; continue;
 }
 0x110f3146 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x110f3162; continue; }
  pc = 0x110f3152; continue;
 }
 0x110f3152 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110f3152; continue; }
  pc = 0x110f3162; continue;
 }
 0x110f3162 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.edi); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f317c => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110f3196); f_11116d20(cpu);
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x110f31bc; continue;
 }
 0x110f31bc => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f31d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f31d0); }
 let mut pc: u32 = 0x110f31d0;
 loop { match pc {
 0x110f31d0 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = 0x1118fd24u32; cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.edi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x2acu32.wrapping_add(cpu.edi); cpu.ebx = v; }
  if !cpu.zf { pc = 0x110f3209; continue; }
  pc = 0x110f31ea; continue;
 }
 0x110f31ea => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f31f4); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x110f32cf; continue;
 }
 0x110f3209 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110f3225; continue; }
  pc = 0x110f320f; continue;
 }
 0x110f320f => {
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  pc = 0x110f329b; continue;
 }
 0x110f3225 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x1118fd24u32); }
  if cpu.zf { pc = 0x110f32cf; continue; }
  pc = 0x110f3231; continue;
 }
 0x110f3231 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f3238); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1118fd24u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x110f3285; continue; }
  pc = 0x110f3243; continue;
 }
 0x110f3243 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0x1118fd24u32); }
  if cpu.cf { pc = 0x110f3285; continue; }
  pc = 0x110f3250; continue;
 }
 0x110f3250 => {
  { let v: u8 = cpu.r8(0x1118fd24u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = 0x1118fd24u32; cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x110f3276; continue; }
  pc = 0x110f3263; continue;
 }
 0x110f3263 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x1118fd24u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110f3263; continue; }
  pc = 0x110f3276; continue;
 }
 0x110f3276 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)).wrapping_sub(cpu.esi); cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  pc = 0x110f32cf; continue;
 }
 0x110f3285 => {
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x110f329b; continue;
 }
 0x110f329b => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f32a2); f_11116d20(cpu);
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x110f32cf; continue;
 }
 0x110f32cf => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { cpu.sub32(cpu.r32(0x264u32.wrapping_add(cpu.edx)), 0x1u32); }
  if !cpu.zf { pc = 0x110f32e4; continue; }
  pc = 0x110f32db; continue;
 }
 0x110f32db => {
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110f32e4); f_110768b0(cpu);
  pc = 0x110f32e4; continue;
 }
 0x110f32e4 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f32f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f32f0); }
 let mut pc: u32 = 0x110f32f0;
 loop { match pc {
 0x110f32f0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114f7d4u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x50u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x2acu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0x2acu32.wrapping_add(cpu.ecx); cpu.ebp = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110f366d; continue; }
  pc = 0x110f3326; continue;
 }
 0x110f3326 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.eax)), cpu.ebx); }
  if cpu.zf { pc = 0x110f366d; continue; }
  pc = 0x110f332f; continue;
 }
 0x110f332f => {
  { cpu.sub32(cpu.r32(0x258u32.wrapping_add(cpu.ecx)), cpu.ebx); }
  if !cpu.zf { pc = 0x110f3468; continue; }
  pc = 0x110f333b; continue;
 }
 0x110f333b => {
  { let v: u32 = 0x1118fd24u32; cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110f3360; continue; }
  pc = 0x110f3344; continue;
 }
 0x110f3344 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x110f334e); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x110f366d; continue;
 }
 0x110f3360 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if !cpu.zf { pc = 0x110f33b4; continue; }
  pc = 0x110f3367; continue;
 }
 0x110f3367 => {
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x110f3384); f_11116d20(cpu);
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x110f366d; continue;
 }
 0x110f33b4 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x1118fd24u32); }
  if cpu.zf { pc = 0x110f366d; continue; }
  pc = 0x110f33c0; continue;
 }
 0x110f33c0 => {
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x110f33c7); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1118fd24u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x110f341b; continue; }
  pc = 0x110f33d3; continue;
 }
 0x110f33d3 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0x1118fd24u32); }
  if cpu.cf { pc = 0x110f341b; continue; }
  pc = 0x110f33e0; continue;
 }
 0x110f33e0 => {
  { let v: u8 = cpu.r8(0x1118fd24u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = 0x1118fd24u32; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x110f3407; continue; }
  pc = 0x110f33f3; continue;
 }
 0x110f33f3 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x1118fd24u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110f33f3; continue; }
  pc = 0x110f3407; continue;
 }
 0x110f3407 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)).wrapping_sub(cpu.edx); cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x110f366d; continue;
 }
 0x110f341b => {
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110f3438); f_11116d20(cpu);
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x110f366d; continue;
 }
 0x110f3468 => {
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x110f34a0; continue; }
  pc = 0x110f3473; continue;
 }
 0x110f3473 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f34a0; continue; }
  pc = 0x110f347f; continue;
 }
 0x110f347f => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f3492; continue; }
  pc = 0x110f3483; continue;
 }
 0x110f3483 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f348f); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f3492; continue;
 }
 0x110f3492 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f349a); f_1109df30(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x70u32.wrapping_add(cpu.esp), v); }
  pc = 0x110f34b4; continue;
 }
 0x110f34a0 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f34ad); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x70u32.wrapping_add(cpu.esp), v); }
  pc = 0x110f34b4; continue;
 }
 0x110f34b4 => {
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x110f34bb); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = cpu.ebx; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110f34da; continue; }
  pc = 0x110f34ca; continue;
 }
 0x110f34ca => {
  { let v = 0x112c4948u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110f34d6); f_110a01f0(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x110f34dc; continue;
 }
 0x110f34da => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x110f34dc; continue;
 }
 0x110f34dc => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ebx | 0xffffffffu32; cpu.ebx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.ebx; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x110f3527; continue; }
  pc = 0x110f34ea; continue;
 }
 0x110f34ea => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x110f34f1); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = 0x1u32; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110f3515; continue; }
  pc = 0x110f3506; continue;
 }
 0x110f3506 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x110f3513); f_11028fc0(cpu);
  pc = 0x110f3517; continue;
 }
 0x110f3515 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x110f3517; continue;
 }
 0x110f3517 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x6cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110f3527); f_11028600(cpu);
  pc = 0x110f3527; continue;
 }
 0x110f3527 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110f3535); f_1109d4a0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x2u32; cpu.w32(0x6cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f354a); f_110287d0(cpu);
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x3u32; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f355b); f_11001840(cpu);
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f3568); f_11065c90(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110f35ac; continue; }
  pc = 0x110f356f; continue;
 }
 0x110f356f => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x110f3576); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = 0x4u32; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110f359a; continue; }
  pc = 0x110f358b; continue;
 }
 0x110f358b => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x110f3598); f_11028fc0(cpu);
  pc = 0x110f359c; continue;
 }
 0x110f359a => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x110f359c; continue;
 }
 0x110f359c => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x6cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110f35ac); f_11028600(cpu);
  pc = 0x110f35ac; continue;
 }
 0x110f35ac => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110f35b6); f_1109d3d0(cpu);
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x5u32; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  cpu.push(0x110f35cb); f_110287d0(cpu);
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x6u32; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f35dc); f_11001840(cpu);
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f35e9); f_11065c90(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110f362d; continue; }
  pc = 0x110f35f0; continue;
 }
 0x110f35f0 => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x110f35f7); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = 0x7u32; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110f361b; continue; }
  pc = 0x110f360c; continue;
 }
 0x110f360c => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x110f3619); f_11028fc0(cpu);
  pc = 0x110f361d; continue;
 }
 0x110f361b => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x110f361d; continue;
 }
 0x110f361d => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x6cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110f362d); f_11028600(cpu);
  pc = 0x110f362d; continue;
 }
 0x110f362d => {
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = 0x3cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110f363b); f_1109d4a0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x3cu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x8u32; cpu.w32(0x6cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f3650); f_110287d0(cpu);
  { let v: u32 = 0x3cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f365d); f_11006f10(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x258u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  cpu.push(0x110f366d); f_110a21f0(cpu);
  pc = 0x110f366d; continue;
 }
 0x110f366d => {
  { let v: u32 = cpu.r32(0x60u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x5cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f3690(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f3690); }
 let mut pc: u32 = 0x110f3690;
 loop { match pc {
 0x110f3690 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x1118fd24u32; cpu.eax = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x2b4u32.wrapping_add(cpu.ecx); cpu.ebx = v; }
  if !cpu.zf { pc = 0x110f36c7; continue; }
  pc = 0x110f36a8; continue;
 }
 0x110f36a8 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f36b2); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x110f3789; continue;
 }
 0x110f36c7 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110f36e3; continue; }
  pc = 0x110f36cd; continue;
 }
 0x110f36cd => {
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  pc = 0x110f3759; continue;
 }
 0x110f36e3 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x1118fd24u32); }
  if cpu.zf { pc = 0x110f3789; continue; }
  pc = 0x110f36ef; continue;
 }
 0x110f36ef => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f36f6); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1118fd24u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x110f3743; continue; }
  pc = 0x110f3701; continue;
 }
 0x110f3701 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0x1118fd24u32); }
  if cpu.cf { pc = 0x110f3743; continue; }
  pc = 0x110f370e; continue;
 }
 0x110f370e => {
  { let v: u8 = cpu.r8(0x1118fd24u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = 0x1118fd24u32; cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x110f3734; continue; }
  pc = 0x110f3721; continue;
 }
 0x110f3721 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x1118fd24u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110f3721; continue; }
  pc = 0x110f3734; continue;
 }
 0x110f3734 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)).wrapping_sub(cpu.esi); cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x110f3789; continue;
 }
 0x110f3743 => {
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x110f3759; continue;
 }
 0x110f3759 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f3760); f_11116d20(cpu);
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x110f3789; continue;
 }
 0x110f3789 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f37bf; continue; }
  pc = 0x110f3794; continue;
 }
 0x110f3794 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f37bf; continue; }
  pc = 0x110f37a0; continue;
 }
 0x110f37a0 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f37b3; continue; }
  pc = 0x110f37a4; continue;
 }
 0x110f37a4 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f37b0); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f37b3; continue;
 }
 0x110f37b3 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f37bb); f_1109d800(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x110f37d4; continue;
 }
 0x110f37bf => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f37cc); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.esi = v; }
  pc = 0x110f37d4; continue;
 }
 0x110f37d4 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110f37db); f_110a1850(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x268u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = 0x25cu32.wrapping_add(cpu.edx); cpu.ebp = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x110f380c; continue; }
  pc = 0x110f37f1; continue;
 }
 0x110f37f1 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110f37fd; continue; }
  pc = 0x110f37f5; continue;
 }
 0x110f37f5 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x110f37fd); f_11006df0(cpu);
  pc = 0x110f37fd; continue;
 }
 0x110f37fd => {
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x110f380c; continue; }
  pc = 0x110f3804; continue;
 }
 0x110f3804 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x110f380c); f_1100c940(cpu);
  pc = 0x110f380c; continue;
 }
 0x110f380c => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x268u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x110f383f; continue; }
  pc = 0x110f381a; continue;
 }
 0x110f381a => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110f3820); f_110e8560(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110f383f; continue; }
  pc = 0x110f3824; continue;
 }
 0x110f3824 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1118202cu32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x110f3834); f_110a18f0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f383f => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x110f3861; continue; }
  pc = 0x110f3843; continue;
 }
 0x110f3843 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f384d); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f3861 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110f387a; continue; }
  pc = 0x110f3867; continue;
 }
 0x110f3867 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  pc = 0x110f38e3; continue;
 }
 0x110f387a => {
  { cpu.sub32(cpu.esi, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x110f3910; continue; }
  pc = 0x110f3882; continue;
 }
 0x110f3882 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f3889); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x110f38d0; continue; }
  pc = 0x110f3891; continue;
 }
 0x110f3891 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.esi, cpu.edx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x110f38d0; continue; }
  pc = 0x110f389a; continue;
 }
 0x110f389a => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x110f38b6; continue; }
  pc = 0x110f38a6; continue;
 }
 0x110f38a6 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110f38a6; continue; }
  pc = 0x110f38b6; continue;
 }
 0x110f38b6 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.edi); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f38d0 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x110f38e3; continue;
 }
 0x110f38e3 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f38ea); f_11116d20(cpu);
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x110f3910; continue;
 }
 0x110f3910 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f3920(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f3920); }
 let mut pc: u32 = 0x110f3920;
 loop { match pc {
 0x110f3920 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x1118fd24u32; cpu.eax = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x2b4u32.wrapping_add(cpu.ecx); cpu.ebx = v; }
  if !cpu.zf { pc = 0x110f3954; continue; }
  pc = 0x110f3933; continue;
 }
 0x110f3933 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f393d); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f3954 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110f3973; continue; }
  pc = 0x110f395a; continue;
 }
 0x110f395a => {
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  pc = 0x110f39f3; continue;
 }
 0x110f3973 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x1118fd24u32); }
  if cpu.zf { pc = 0x110f3a23; continue; }
  pc = 0x110f397f; continue;
 }
 0x110f397f => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f3986); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1118fd24u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x110f39dd; continue; }
  pc = 0x110f3991; continue;
 }
 0x110f3991 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0x1118fd24u32); }
  if cpu.cf { pc = 0x110f39dd; continue; }
  pc = 0x110f399e; continue;
 }
 0x110f399e => {
  { let v: u8 = cpu.r8(0x1118fd24u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = 0x1118fd24u32; cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x110f39c4; continue; }
  pc = 0x110f39b1; continue;
 }
 0x110f39b1 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x1118fd24u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110f39b1; continue; }
  pc = 0x110f39c4; continue;
 }
 0x110f39c4 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f39dd => {
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x110f39f3; continue;
 }
 0x110f39f3 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f39fa); f_11116d20(cpu);
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x110f3a23; continue;
 }
 0x110f3a23 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f3a30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f3a30); }
 let mut pc: u32 = 0x110f3a30;
 loop { match pc {
 0x110f3a30 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114f834u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x4cu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x60u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  if cpu.zf { pc = 0x110f3a86; continue; }
  pc = 0x110f3a59; continue;
 }
 0x110f3a59 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f3a86; continue; }
  pc = 0x110f3a65; continue;
 }
 0x110f3a65 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f3a78; continue; }
  pc = 0x110f3a69; continue;
 }
 0x110f3a69 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f3a75); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f3a78; continue;
 }
 0x110f3a78 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f3a80); f_1109df30(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x6cu32.wrapping_add(cpu.esp), v); }
  pc = 0x110f3a9e; continue;
 }
 0x110f3a86 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f3a93); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x6cu32.wrapping_add(cpu.esp), v); }
  pc = 0x110f3a9e; continue;
 }
 0x110f3a9e => {
  { let v = cpu.rf32(0x111a8210u32); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x2c0u32.wrapping_add(cpu.edi)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if !cpu.zf { pc = 0x110f3b40; continue; }
  pc = 0x110f3ab5; continue;
 }
 0x110f3ab5 => {
  { let v = cpu.rf32(0x111a8210u32); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x11153200u32); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x2c4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x2c0u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  if cpu.zf { pc = 0x110f3b40; continue; }
  pc = 0x110f3ad5; continue;
 }
 0x110f3ad5 => {
  { let v: u32 = cpu.r32(0x2c8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11196960u32); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.edx = v; }
  { let v: u32 = cpu.esp; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = (cpu.r32(0x34u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esp; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x80u32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x80u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f3b40); f_11077bc0(cpu);
  pc = 0x110f3b40; continue;
 }
 0x110f3b40 => {
  { let v: u32 = cpu.r32(0x2b4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = 0x2b4u32.wrapping_add(cpu.edi); cpu.ebp = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x110f3e55; continue; }
  pc = 0x110f3b56; continue;
 }
 0x110f3b56 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.eax)), cpu.esi); }
  if cpu.zf { pc = 0x110f3e55; continue; }
  pc = 0x110f3b5f; continue;
 }
 0x110f3b5f => {
  { cpu.sub32(cpu.r32(0x268u32.wrapping_add(cpu.edi)), cpu.esi); }
  if !cpu.zf { pc = 0x110f3c99; continue; }
  pc = 0x110f3b6b; continue;
 }
 0x110f3b6b => {
  { let v: u32 = 0x1118fd24u32; cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x110f3b91; continue; }
  pc = 0x110f3b74; continue;
 }
 0x110f3b74 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x110f3b7e); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.edx), v); }
  pc = 0x110f3e55; continue;
 }
 0x110f3b91 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if !cpu.zf { pc = 0x110f3be5; continue; }
  pc = 0x110f3b98; continue;
 }
 0x110f3b98 => {
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110f3bb5); f_11116d20(cpu);
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x110f3e55; continue;
 }
 0x110f3be5 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x1118fd24u32); }
  if cpu.zf { pc = 0x110f3e55; continue; }
  pc = 0x110f3bf1; continue;
 }
 0x110f3bf1 => {
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x110f3bf8); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1118fd24u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x110f3c4c; continue; }
  pc = 0x110f3c04; continue;
 }
 0x110f3c04 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0x1118fd24u32); }
  if cpu.cf { pc = 0x110f3c4c; continue; }
  pc = 0x110f3c11; continue;
 }
 0x110f3c11 => {
  { let v: u8 = cpu.r8(0x1118fd24u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = 0x1118fd24u32; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x110f3c38; continue; }
  pc = 0x110f3c24; continue;
 }
 0x110f3c24 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x1118fd24u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110f3c24; continue; }
  pc = 0x110f3c38; continue;
 }
 0x110f3c38 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)).wrapping_sub(cpu.edx); cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x110f3e55; continue;
 }
 0x110f3c4c => {
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110f3c69); f_11116d20(cpu);
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x110f3e55; continue;
 }
 0x110f3c99 => {
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x110f3ca0); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.esi); }
  { let v: u32 = cpu.esi; cpu.w32(0x64u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110f3cbd; continue; }
  pc = 0x110f3caf; continue;
 }
 0x110f3caf => {
  { let v = 0x112c4948u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110f3cbb); f_110a01f0(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x110f3cbd; continue;
 }
 0x110f3cbd => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ebx | 0xffffffffu32; cpu.ebx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.ebx; cpu.w32(0x64u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x110f3d0f; continue; }
  pc = 0x110f3ccb; continue;
 }
 0x110f3ccb => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x110f3cd2); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u32 = 0x1u32; cpu.w32(0x64u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110f3cf6; continue; }
  pc = 0x110f3ce7; continue;
 }
 0x110f3ce7 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x110f3cf4); f_11028fc0(cpu);
  pc = 0x110f3cf8; continue;
 }
 0x110f3cf6 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x110f3cf8; continue;
 }
 0x110f3cf8 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110f3d0c); f_11028600(cpu);
  { let v: u32 = cpu.ebx | 0xffffffffu32; cpu.ebx = v; }
  pc = 0x110f3d0f; continue;
 }
 0x110f3d0f => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110f3d19); f_1109d4a0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x2u32; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f3d2e); f_110287d0(cpu);
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x3u32; cpu.w32(0x64u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f3d3f); f_11001840(cpu);
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x64u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f3d4c); f_11065c90(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110f3d97; continue; }
  pc = 0x110f3d53; continue;
 }
 0x110f3d53 => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x110f3d5a); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u32 = 0x4u32; cpu.w32(0x64u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110f3d7e; continue; }
  pc = 0x110f3d6f; continue;
 }
 0x110f3d6f => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x110f3d7c); f_11028fc0(cpu);
  pc = 0x110f3d80; continue;
 }
 0x110f3d7e => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x110f3d80; continue;
 }
 0x110f3d80 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110f3d94); f_11028600(cpu);
  { let v: u32 = cpu.ebx | 0xffffffffu32; cpu.ebx = v; }
  pc = 0x110f3d97; continue;
 }
 0x110f3d97 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110f3da1); f_1109d3d0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x5u32; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f3db6); f_110287d0(cpu);
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x6u32; cpu.w32(0x64u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f3dc7); f_11001840(cpu);
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x64u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f3dd4); f_11065c90(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110f3e19; continue; }
  pc = 0x110f3ddb; continue;
 }
 0x110f3ddb => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x110f3de2); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.ebp, cpu.ebp); }
  { let v: u32 = 0x7u32; cpu.w32(0x64u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110f3e07; continue; }
  pc = 0x110f3df7; continue;
 }
 0x110f3df7 => {
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x110f3e05); f_11028fc0(cpu);
  pc = 0x110f3e09; continue;
 }
 0x110f3e07 => {
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  pc = 0x110f3e09; continue;
 }
 0x110f3e09 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110f3e19); f_11028600(cpu);
  pc = 0x110f3e19; continue;
 }
 0x110f3e19 => {
  { let v: u32 = cpu.r32(0x6cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x3cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110f3e27); f_1109d4a0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x38u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x8u32; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f3e3c); f_110287d0(cpu);
  { let v: u32 = 0x38u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x64u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f3e49); f_11006f10(cpu);
  { let v: u32 = cpu.r32(0x268u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110f3e55); f_110a21f0(cpu);
  pc = 0x110f3e55; continue;
 }
 0x110f3e55 => {
  { let v: u32 = cpu.r32(0x5cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x58u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f3e70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f3e70); }
 let mut pc: u32 = 0x110f3e70;
 loop { match pc {
 0x110f3e70 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x1118fd24u32; cpu.eax = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x2b8u32.wrapping_add(cpu.ecx); cpu.ebx = v; }
  if !cpu.zf { pc = 0x110f3ea7; continue; }
  pc = 0x110f3e88; continue;
 }
 0x110f3e88 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f3e92); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x110f3f69; continue;
 }
 0x110f3ea7 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110f3ec3; continue; }
  pc = 0x110f3ead; continue;
 }
 0x110f3ead => {
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  pc = 0x110f3f39; continue;
 }
 0x110f3ec3 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x1118fd24u32); }
  if cpu.zf { pc = 0x110f3f69; continue; }
  pc = 0x110f3ecf; continue;
 }
 0x110f3ecf => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f3ed6); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1118fd24u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x110f3f23; continue; }
  pc = 0x110f3ee1; continue;
 }
 0x110f3ee1 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0x1118fd24u32); }
  if cpu.cf { pc = 0x110f3f23; continue; }
  pc = 0x110f3eee; continue;
 }
 0x110f3eee => {
  { let v: u8 = cpu.r8(0x1118fd24u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = 0x1118fd24u32; cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x110f3f14; continue; }
  pc = 0x110f3f01; continue;
 }
 0x110f3f01 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x1118fd24u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110f3f01; continue; }
  pc = 0x110f3f14; continue;
 }
 0x110f3f14 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)).wrapping_sub(cpu.esi); cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x110f3f69; continue;
 }
 0x110f3f23 => {
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x110f3f39; continue;
 }
 0x110f3f39 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f3f40); f_11116d20(cpu);
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x110f3f69; continue;
 }
 0x110f3f69 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f3f9f; continue; }
  pc = 0x110f3f74; continue;
 }
 0x110f3f74 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f3f9f; continue; }
  pc = 0x110f3f80; continue;
 }
 0x110f3f80 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f3f93; continue; }
  pc = 0x110f3f84; continue;
 }
 0x110f3f84 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f3f90); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f3f93; continue;
 }
 0x110f3f93 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f3f9b); f_1109d800(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x110f3fb4; continue;
 }
 0x110f3f9f => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f3fac); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.esi = v; }
  pc = 0x110f3fb4; continue;
 }
 0x110f3fb4 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110f3fbb); f_110a1850(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x278u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = 0x26cu32.wrapping_add(cpu.edx); cpu.ebp = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x110f3fec; continue; }
  pc = 0x110f3fd1; continue;
 }
 0x110f3fd1 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110f3fdd; continue; }
  pc = 0x110f3fd5; continue;
 }
 0x110f3fd5 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x110f3fdd); f_11006df0(cpu);
  pc = 0x110f3fdd; continue;
 }
 0x110f3fdd => {
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x110f3fec; continue; }
  pc = 0x110f3fe4; continue;
 }
 0x110f3fe4 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x110f3fec); f_1100c940(cpu);
  pc = 0x110f3fec; continue;
 }
 0x110f3fec => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x278u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x110f401f; continue; }
  pc = 0x110f3ffa; continue;
 }
 0x110f3ffa => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110f4000); f_110e8560(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110f401f; continue; }
  pc = 0x110f4004; continue;
 }
 0x110f4004 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1118202cu32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x110f4014); f_110a18f0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f401f => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x110f4041; continue; }
  pc = 0x110f4023; continue;
 }
 0x110f4023 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f402d); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f4041 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110f405a; continue; }
  pc = 0x110f4047; continue;
 }
 0x110f4047 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  pc = 0x110f40c3; continue;
 }
 0x110f405a => {
  { cpu.sub32(cpu.esi, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x110f40f0; continue; }
  pc = 0x110f4062; continue;
 }
 0x110f4062 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f4069); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x110f40b0; continue; }
  pc = 0x110f4071; continue;
 }
 0x110f4071 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.esi, cpu.edx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x110f40b0; continue; }
  pc = 0x110f407a; continue;
 }
 0x110f407a => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x110f4096; continue; }
  pc = 0x110f4086; continue;
 }
 0x110f4086 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110f4086; continue; }
  pc = 0x110f4096; continue;
 }
 0x110f4096 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.edi); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f40b0 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x110f40c3; continue;
 }
 0x110f40c3 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f40ca); f_11116d20(cpu);
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x110f40f0; continue;
 }
 0x110f40f0 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f4100(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f4100); }
 let mut pc: u32 = 0x110f4100;
 loop { match pc {
 0x110f4100 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x1118fd24u32; cpu.eax = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x2b8u32.wrapping_add(cpu.ecx); cpu.ebx = v; }
  if !cpu.zf { pc = 0x110f4134; continue; }
  pc = 0x110f4113; continue;
 }
 0x110f4113 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f411d); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f4134 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110f4153; continue; }
  pc = 0x110f413a; continue;
 }
 0x110f413a => {
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  pc = 0x110f41d3; continue;
 }
 0x110f4153 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x1118fd24u32); }
  if cpu.zf { pc = 0x110f4203; continue; }
  pc = 0x110f415f; continue;
 }
 0x110f415f => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f4166); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1118fd24u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x110f41bd; continue; }
  pc = 0x110f4171; continue;
 }
 0x110f4171 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0x1118fd24u32); }
  if cpu.cf { pc = 0x110f41bd; continue; }
  pc = 0x110f417e; continue;
 }
 0x110f417e => {
  { let v: u8 = cpu.r8(0x1118fd24u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = 0x1118fd24u32; cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x110f41a4; continue; }
  pc = 0x110f4191; continue;
 }
 0x110f4191 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x1118fd24u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110f4191; continue; }
  pc = 0x110f41a4; continue;
 }
 0x110f41a4 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f41bd => {
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x110f41d3; continue;
 }
 0x110f41d3 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f41da); f_11116d20(cpu);
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x110f4203; continue;
 }
 0x110f4203 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f4210(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f4210); }
 let mut pc: u32 = 0x110f4210;
 loop { match pc {
 0x110f4210 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114f894u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x50u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x2b8u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0x2b8u32.wrapping_add(cpu.ecx); cpu.ebp = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110f458d; continue; }
  pc = 0x110f4246; continue;
 }
 0x110f4246 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.eax)), cpu.ebx); }
  if cpu.zf { pc = 0x110f458d; continue; }
  pc = 0x110f424f; continue;
 }
 0x110f424f => {
  { cpu.sub32(cpu.r32(0x278u32.wrapping_add(cpu.ecx)), cpu.ebx); }
  if !cpu.zf { pc = 0x110f4388; continue; }
  pc = 0x110f425b; continue;
 }
 0x110f425b => {
  { let v: u32 = 0x1118fd24u32; cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110f4280; continue; }
  pc = 0x110f4264; continue;
 }
 0x110f4264 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x110f426e); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x110f458d; continue;
 }
 0x110f4280 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if !cpu.zf { pc = 0x110f42d4; continue; }
  pc = 0x110f4287; continue;
 }
 0x110f4287 => {
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x110f42a4); f_11116d20(cpu);
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x110f458d; continue;
 }
 0x110f42d4 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x1118fd24u32); }
  if cpu.zf { pc = 0x110f458d; continue; }
  pc = 0x110f42e0; continue;
 }
 0x110f42e0 => {
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x110f42e7); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1118fd24u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x110f433b; continue; }
  pc = 0x110f42f3; continue;
 }
 0x110f42f3 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0x1118fd24u32); }
  if cpu.cf { pc = 0x110f433b; continue; }
  pc = 0x110f4300; continue;
 }
 0x110f4300 => {
  { let v: u8 = cpu.r8(0x1118fd24u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = 0x1118fd24u32; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x110f4327; continue; }
  pc = 0x110f4313; continue;
 }
 0x110f4313 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x1118fd24u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110f4313; continue; }
  pc = 0x110f4327; continue;
 }
 0x110f4327 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)).wrapping_sub(cpu.edx); cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x110f458d; continue;
 }
 0x110f433b => {
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110f4358); f_11116d20(cpu);
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x110f458d; continue;
 }
 0x110f4388 => {
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x110f43c0; continue; }
  pc = 0x110f4393; continue;
 }
 0x110f4393 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f43c0; continue; }
  pc = 0x110f439f; continue;
 }
 0x110f439f => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f43b2; continue; }
  pc = 0x110f43a3; continue;
 }
 0x110f43a3 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f43af); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f43b2; continue;
 }
 0x110f43b2 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f43ba); f_1109df30(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x70u32.wrapping_add(cpu.esp), v); }
  pc = 0x110f43d4; continue;
 }
 0x110f43c0 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f43cd); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x70u32.wrapping_add(cpu.esp), v); }
  pc = 0x110f43d4; continue;
 }
 0x110f43d4 => {
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x110f43db); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = cpu.ebx; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110f43fa; continue; }
  pc = 0x110f43ea; continue;
 }
 0x110f43ea => {
  { let v = 0x112c4948u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110f43f6); f_110a01f0(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x110f43fc; continue;
 }
 0x110f43fa => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x110f43fc; continue;
 }
 0x110f43fc => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ebx | 0xffffffffu32; cpu.ebx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.ebx; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x110f4447; continue; }
  pc = 0x110f440a; continue;
 }
 0x110f440a => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x110f4411); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = 0x1u32; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110f4435; continue; }
  pc = 0x110f4426; continue;
 }
 0x110f4426 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x110f4433); f_11028fc0(cpu);
  pc = 0x110f4437; continue;
 }
 0x110f4435 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x110f4437; continue;
 }
 0x110f4437 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x6cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110f4447); f_11028600(cpu);
  pc = 0x110f4447; continue;
 }
 0x110f4447 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110f4455); f_1109d4a0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x2u32; cpu.w32(0x6cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f446a); f_110287d0(cpu);
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x3u32; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f447b); f_11001840(cpu);
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f4488); f_11065c90(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110f44cc; continue; }
  pc = 0x110f448f; continue;
 }
 0x110f448f => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x110f4496); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = 0x4u32; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110f44ba; continue; }
  pc = 0x110f44ab; continue;
 }
 0x110f44ab => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x110f44b8); f_11028fc0(cpu);
  pc = 0x110f44bc; continue;
 }
 0x110f44ba => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x110f44bc; continue;
 }
 0x110f44bc => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x6cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110f44cc); f_11028600(cpu);
  pc = 0x110f44cc; continue;
 }
 0x110f44cc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110f44d6); f_1109d3d0(cpu);
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x5u32; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  cpu.push(0x110f44eb); f_110287d0(cpu);
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x6u32; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f44fc); f_11001840(cpu);
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f4509); f_11065c90(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110f454d; continue; }
  pc = 0x110f4510; continue;
 }
 0x110f4510 => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x110f4517); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = 0x7u32; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110f453b; continue; }
  pc = 0x110f452c; continue;
 }
 0x110f452c => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x110f4539); f_11028fc0(cpu);
  pc = 0x110f453d; continue;
 }
 0x110f453b => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x110f453d; continue;
 }
 0x110f453d => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x6cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110f454d); f_11028600(cpu);
  pc = 0x110f454d; continue;
 }
 0x110f454d => {
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = 0x3cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110f455b); f_1109d4a0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x3cu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x8u32; cpu.w32(0x6cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f4570); f_110287d0(cpu);
  { let v: u32 = 0x3cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f457d); f_11006f10(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x278u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  cpu.push(0x110f458d); f_110a21f0(cpu);
  pc = 0x110f458d; continue;
 }
 0x110f458d => {
  { let v: u32 = cpu.r32(0x60u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x5cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f45b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f45b0); }
 let mut pc: u32 = 0x110f45b0;
 loop { match pc {
 0x110f45b0 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x1118fd24u32; cpu.eax = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x2b0u32.wrapping_add(cpu.ecx); cpu.ebx = v; }
  if !cpu.zf { pc = 0x110f45e7; continue; }
  pc = 0x110f45c8; continue;
 }
 0x110f45c8 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f45d2); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x110f46a9; continue;
 }
 0x110f45e7 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110f4603; continue; }
  pc = 0x110f45ed; continue;
 }
 0x110f45ed => {
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  pc = 0x110f4679; continue;
 }
 0x110f4603 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x1118fd24u32); }
  if cpu.zf { pc = 0x110f46a9; continue; }
  pc = 0x110f460f; continue;
 }
 0x110f460f => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f4616); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1118fd24u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x110f4663; continue; }
  pc = 0x110f4621; continue;
 }
 0x110f4621 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0x1118fd24u32); }
  if cpu.cf { pc = 0x110f4663; continue; }
  pc = 0x110f462e; continue;
 }
 0x110f462e => {
  { let v: u8 = cpu.r8(0x1118fd24u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = 0x1118fd24u32; cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x110f4654; continue; }
  pc = 0x110f4641; continue;
 }
 0x110f4641 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x1118fd24u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110f4641; continue; }
  pc = 0x110f4654; continue;
 }
 0x110f4654 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)).wrapping_sub(cpu.esi); cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x110f46a9; continue;
 }
 0x110f4663 => {
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x110f4679; continue;
 }
 0x110f4679 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f4680); f_11116d20(cpu);
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x110f46a9; continue;
 }
 0x110f46a9 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f46df; continue; }
  pc = 0x110f46b4; continue;
 }
 0x110f46b4 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f46df; continue; }
  pc = 0x110f46c0; continue;
 }
 0x110f46c0 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f46d3; continue; }
  pc = 0x110f46c4; continue;
 }
 0x110f46c4 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f46d0); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f46d3; continue;
 }
 0x110f46d3 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f46db); f_1109d800(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x110f46f4; continue;
 }
 0x110f46df => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f46ec); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.esi = v; }
  pc = 0x110f46f4; continue;
 }
 0x110f46f4 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110f46fb); f_110a1850(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x288u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = 0x27cu32.wrapping_add(cpu.edx); cpu.ebp = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x110f472c; continue; }
  pc = 0x110f4711; continue;
 }
 0x110f4711 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110f471d; continue; }
  pc = 0x110f4715; continue;
 }
 0x110f4715 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x110f471d); f_11006df0(cpu);
  pc = 0x110f471d; continue;
 }
 0x110f471d => {
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x110f472c; continue; }
  pc = 0x110f4724; continue;
 }
 0x110f4724 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x110f472c); f_1100c940(cpu);
  pc = 0x110f472c; continue;
 }
 0x110f472c => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x288u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x110f475f; continue; }
  pc = 0x110f473a; continue;
 }
 0x110f473a => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110f4740); f_110e8560(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110f475f; continue; }
  pc = 0x110f4744; continue;
 }
 0x110f4744 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1118202cu32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x110f4754); f_110a18f0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f475f => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x110f4781; continue; }
  pc = 0x110f4763; continue;
 }
 0x110f4763 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f476d); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f4781 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110f479a; continue; }
  pc = 0x110f4787; continue;
 }
 0x110f4787 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  pc = 0x110f4803; continue;
 }
 0x110f479a => {
  { cpu.sub32(cpu.esi, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x110f4830; continue; }
  pc = 0x110f47a2; continue;
 }
 0x110f47a2 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f47a9); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x110f47f0; continue; }
  pc = 0x110f47b1; continue;
 }
 0x110f47b1 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.esi, cpu.edx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x110f47f0; continue; }
  pc = 0x110f47ba; continue;
 }
 0x110f47ba => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x110f47d6; continue; }
  pc = 0x110f47c6; continue;
 }
 0x110f47c6 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110f47c6; continue; }
  pc = 0x110f47d6; continue;
 }
 0x110f47d6 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.edi); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f47f0 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x110f4803; continue;
 }
 0x110f4803 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f480a); f_11116d20(cpu);
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x110f4830; continue;
 }
 0x110f4830 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f4840(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f4840); }
 let mut pc: u32 = 0x110f4840;
 loop { match pc {
 0x110f4840 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x1118fd24u32; cpu.eax = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x2b0u32.wrapping_add(cpu.ecx); cpu.ebx = v; }
  if !cpu.zf { pc = 0x110f4874; continue; }
  pc = 0x110f4853; continue;
 }
 0x110f4853 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f485d); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f4874 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110f4893; continue; }
  pc = 0x110f487a; continue;
 }
 0x110f487a => {
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  pc = 0x110f4913; continue;
 }
 0x110f4893 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x1118fd24u32); }
  if cpu.zf { pc = 0x110f4943; continue; }
  pc = 0x110f489f; continue;
 }
 0x110f489f => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f48a6); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1118fd24u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x110f48fd; continue; }
  pc = 0x110f48b1; continue;
 }
 0x110f48b1 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0x1118fd24u32); }
  if cpu.cf { pc = 0x110f48fd; continue; }
  pc = 0x110f48be; continue;
 }
 0x110f48be => {
  { let v: u8 = cpu.r8(0x1118fd24u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = 0x1118fd24u32; cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x110f48e4; continue; }
  pc = 0x110f48d1; continue;
 }
 0x110f48d1 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x1118fd24u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110f48d1; continue; }
  pc = 0x110f48e4; continue;
 }
 0x110f48e4 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f48fd => {
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x110f4913; continue;
 }
 0x110f4913 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f491a); f_11116d20(cpu);
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x110f4943; continue;
 }
 0x110f4943 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f4950(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f4950); }
 let mut pc: u32 = 0x110f4950;
 loop { match pc {
 0x110f4950 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114f8ecu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x4cu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { cpu.sub32(cpu.ecx, cpu.esi); }
  { let v = cpu.edi; cpu.push(v); }
  if cpu.zf { pc = 0x110f4998; continue; }
  pc = 0x110f497b; continue;
 }
 0x110f497b => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.ecx)), 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x110f4998; continue; }
  pc = 0x110f4981; continue;
 }
 0x110f4981 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x110f4989); f_110288a0(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110f4990); f_1109df30(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x6cu32.wrapping_add(cpu.esp), v); }
  pc = 0x110f49ae; continue;
 }
 0x110f4998 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110f49a5); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x6cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  pc = 0x110f49ae; continue;
 }
 0x110f49ae => {
  { let v: u32 = cpu.r32(0x1e8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x110f4ab8; continue; }
  pc = 0x110f49bc; continue;
 }
 0x110f49bc => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.eax)), cpu.esi); }
  if cpu.zf { pc = 0x110f4ab8; continue; }
  pc = 0x110f49c5; continue;
 }
 0x110f49c5 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(0x110f49cb); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x112c7bc0u32; cpu.push(v); }
  cpu.push(0x110f49d6); f_11065a20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x110f49f5; continue; }
  pc = 0x110f49dd; continue;
 }
 0x110f49dd => {
  { let v: u32 = cpu.r32(0x1e8u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110f49ed); f_110fe130(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110f4ab8; continue; }
  pc = 0x110f49f5; continue;
 }
 0x110f49f5 => {
  { let v: u32 = cpu.r32(0x1e8u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110f4a03); f_11065970(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if !cpu.zf { pc = 0x110f4a26; continue; }
  pc = 0x110f4a0a; continue;
 }
 0x110f4a0a => {
  { let v: u32 = cpu.r32(0x1e8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x11173990u32; cpu.push(v); }
  let t = cpu.r32(0x111969dcu32); cpu.push(0x110f4a1e); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f4db0; continue;
 }
 0x110f4a26 => {
  let t = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.push(0x110f4a29); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v = 0x111a7d08u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110f4a37); f_110a2980(cpu);
  { let v = 0x111a8750u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110f4a43); f_110a2980(cpu);
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110f4a4a); f_110a2ac0(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = 0x6cu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0xc0u32.wrapping_add(cpu.edx)); cpu.push(0x110f4a59); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x11173980u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x0u32; cpu.w32(0x70u32.wrapping_add(cpu.esp), v); }
  let t = cpu.r32(0x11196b4cu32); cpu.push(0x110f4a73); cpu.call(t);
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x64u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110f4aa2; continue; }
  pc = 0x110f4a86; continue;
 }
 0x110f4a86 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x110f4aa2; continue; }
  pc = 0x110f4a97; continue;
 }
 0x110f4a97 => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x110f4aa2; continue; }
  pc = 0x110f4a9b; continue;
 }
 0x110f4a9b => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x110f4aa2); f_11007780(cpu);
  pc = 0x110f4aa2; continue;
 }
 0x110f4aa2 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f4db0; continue; }
  pc = 0x110f4aaa; continue;
 }
 0x110f4aaa => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x110f4ab3); cpu.call(t);
  pc = 0x110f4db0; continue;
 }
 0x110f4ab8 => {
  { let v: u32 = cpu.r32(0x2b0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = 0x2b0u32.wrapping_add(cpu.ebx); cpu.ebp = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x110f4db0; continue; }
  pc = 0x110f4acc; continue;
 }
 0x110f4acc => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.eax)), cpu.esi); }
  if cpu.zf { pc = 0x110f4db0; continue; }
  pc = 0x110f4ad5; continue;
 }
 0x110f4ad5 => {
  { cpu.sub32(cpu.r32(0x288u32.wrapping_add(cpu.ebx)), cpu.esi); }
  if !cpu.zf { pc = 0x110f4bc2; continue; }
  pc = 0x110f4ae1; continue;
 }
 0x110f4ae1 => {
  { let v: u32 = 0x1118fd24u32; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x110f4b07; continue; }
  pc = 0x110f4aea; continue;
 }
 0x110f4aea => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x110f4af4); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x110f4db0; continue;
 }
 0x110f4b07 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if !cpu.zf { pc = 0x110f4b5b; continue; }
  pc = 0x110f4b0e; continue;
 }
 0x110f4b0e => {
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110f4b2b); f_11116d20(cpu);
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x110f4db0; continue;
 }
 0x110f4b5b => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x1118fd24u32); }
  if cpu.zf { pc = 0x110f4db0; continue; }
  pc = 0x110f4b67; continue;
 }
 0x110f4b67 => {
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x110f4b6e); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1118fd24u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x110f4b0e; continue; }
  pc = 0x110f4b7a; continue;
 }
 0x110f4b7a => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0x1118fd24u32); }
  if cpu.cf { pc = 0x110f4b0e; continue; }
  pc = 0x110f4b87; continue;
 }
 0x110f4b87 => {
  { let v: u8 = cpu.r8(0x1118fd24u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = 0x1118fd24u32; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x110f4bae; continue; }
  pc = 0x110f4b9a; continue;
 }
 0x110f4b9a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x1118fd24u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110f4b9a; continue; }
  pc = 0x110f4bae; continue;
 }
 0x110f4bae => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)).wrapping_sub(cpu.edx); cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x110f4db0; continue;
 }
 0x110f4bc2 => {
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x110f4bc9); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.esi); }
  { let v: u32 = 0x1u32; cpu.w32(0x64u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110f4bea; continue; }
  pc = 0x110f4bdc; continue;
 }
 0x110f4bdc => {
  { let v = 0x112c4948u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110f4be8); f_110a01f0(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x110f4bea; continue;
 }
 0x110f4bea => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x64u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110f4c3e; continue; }
  pc = 0x110f4bf9; continue;
 }
 0x110f4bf9 => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x110f4c00); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = 0x2u32; cpu.w32(0x64u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110f4c24; continue; }
  pc = 0x110f4c15; continue;
 }
 0x110f4c15 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x110f4c22); f_11028fc0(cpu);
  pc = 0x110f4c26; continue;
 }
 0x110f4c24 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x110f4c26; continue;
 }
 0x110f4c26 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110f4c3a); f_11028600(cpu);
  { let v: u32 = cpu.r32(0x6cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  pc = 0x110f4c3e; continue;
 }
 0x110f4c3e => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110f4c48); f_1109d4a0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x3u32; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f4c5d); f_110287d0(cpu);
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x64u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f4c6e); f_11006f10(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110f4cba; continue; }
  pc = 0x110f4c75; continue;
 }
 0x110f4c75 => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x110f4c7c); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = 0x4u32; cpu.w32(0x64u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110f4ca0; continue; }
  pc = 0x110f4c91; continue;
 }
 0x110f4c91 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x110f4c9e); f_11028fc0(cpu);
  pc = 0x110f4ca2; continue;
 }
 0x110f4ca0 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x110f4ca2; continue;
 }
 0x110f4ca2 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110f4cb6); f_11028600(cpu);
  { let v: u32 = cpu.r32(0x6cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  pc = 0x110f4cba; continue;
 }
 0x110f4cba => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110f4cc4); f_1109d3d0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x5u32; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f4cd9); f_110287d0(cpu);
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x64u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f4cea); f_11006f10(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110f4d36; continue; }
  pc = 0x110f4cf1; continue;
 }
 0x110f4cf1 => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x110f4cf8); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = 0x6u32; cpu.w32(0x64u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110f4d1c; continue; }
  pc = 0x110f4d0d; continue;
 }
 0x110f4d0d => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x110f4d1a); f_11028fc0(cpu);
  pc = 0x110f4d1e; continue;
 }
 0x110f4d1c => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x110f4d1e; continue;
 }
 0x110f4d1e => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110f4d32); f_11028600(cpu);
  { let v: u32 = cpu.r32(0x6cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  pc = 0x110f4d36; continue;
 }
 0x110f4d36 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x3cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110f4d40); f_1109d4a0(cpu);
  { let v: u32 = 0x38u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x7u32; cpu.w32(0x64u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  cpu.push(0x110f4d55); f_110287d0(cpu);
  { let v: u32 = 0x38u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x64u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f4d66); f_11006f10(cpu);
  { let v: u32 = cpu.r32(0x288u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  cpu.push(0x110f4d71); f_110e8350(cpu);
  { let v: u32 = cpu.r32(0x6cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x1116e370u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110f4d84); f_110f9020(cpu);
  { let v: u32 = cpu.r32(0x1e8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110f4da4; continue; }
  pc = 0x110f4d8e; continue;
 }
 0x110f4d8e => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x110f4da4; continue; }
  pc = 0x110f4d95; continue;
 }
 0x110f4d95 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x1117ac94u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110f4da4); f_110f8ee0(cpu);
  pc = 0x110f4da4; continue;
 }
 0x110f4da4 => {
  { let v: u32 = cpu.r32(0x288u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110f4db0); f_110a21f0(cpu);
  pc = 0x110f4db0; continue;
 }
 0x110f4db0 => {
  { let v: u32 = cpu.r32(0x5cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x58u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f4dd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f4dd0); }
 let mut pc: u32 = 0x110f4dd0;
 loop { match pc {
 0x110f4dd0 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x1118fd24u32; cpu.eax = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x2bcu32.wrapping_add(cpu.ecx); cpu.ebx = v; }
  if !cpu.zf { pc = 0x110f4e07; continue; }
  pc = 0x110f4de8; continue;
 }
 0x110f4de8 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f4df2); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x110f4ec9; continue;
 }
 0x110f4e07 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110f4e23; continue; }
  pc = 0x110f4e0d; continue;
 }
 0x110f4e0d => {
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  pc = 0x110f4e99; continue;
 }
 0x110f4e23 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x1118fd24u32); }
  if cpu.zf { pc = 0x110f4ec9; continue; }
  pc = 0x110f4e2f; continue;
 }
 0x110f4e2f => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f4e36); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1118fd24u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x110f4e83; continue; }
  pc = 0x110f4e41; continue;
 }
 0x110f4e41 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0x1118fd24u32); }
  if cpu.cf { pc = 0x110f4e83; continue; }
  pc = 0x110f4e4e; continue;
 }
 0x110f4e4e => {
  { let v: u8 = cpu.r8(0x1118fd24u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = 0x1118fd24u32; cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x110f4e74; continue; }
  pc = 0x110f4e61; continue;
 }
 0x110f4e61 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x1118fd24u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110f4e61; continue; }
  pc = 0x110f4e74; continue;
 }
 0x110f4e74 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)).wrapping_sub(cpu.esi); cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x110f4ec9; continue;
 }
 0x110f4e83 => {
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x110f4e99; continue;
 }
 0x110f4e99 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f4ea0); f_11116d20(cpu);
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x110f4ec9; continue;
 }
 0x110f4ec9 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f4eff; continue; }
  pc = 0x110f4ed4; continue;
 }
 0x110f4ed4 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f4eff; continue; }
  pc = 0x110f4ee0; continue;
 }
 0x110f4ee0 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f4ef3; continue; }
  pc = 0x110f4ee4; continue;
 }
 0x110f4ee4 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f4ef0); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f4ef3; continue;
 }
 0x110f4ef3 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f4efb); f_1109d800(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x110f4f14; continue;
 }
 0x110f4eff => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f4f0c); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.esi = v; }
  pc = 0x110f4f14; continue;
 }
 0x110f4f14 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110f4f1b); f_110a1850(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x298u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = 0x28cu32.wrapping_add(cpu.edx); cpu.ebp = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x110f4f4c; continue; }
  pc = 0x110f4f31; continue;
 }
 0x110f4f31 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110f4f3d; continue; }
  pc = 0x110f4f35; continue;
 }
 0x110f4f35 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x110f4f3d); f_11006df0(cpu);
  pc = 0x110f4f3d; continue;
 }
 0x110f4f3d => {
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x110f4f4c; continue; }
  pc = 0x110f4f44; continue;
 }
 0x110f4f44 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x110f4f4c); f_1100c940(cpu);
  pc = 0x110f4f4c; continue;
 }
 0x110f4f4c => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x298u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x110f4f7f; continue; }
  pc = 0x110f4f5a; continue;
 }
 0x110f4f5a => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110f4f60); f_110e8560(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110f4f7f; continue; }
  pc = 0x110f4f64; continue;
 }
 0x110f4f64 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1118202cu32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x110f4f74); f_110a18f0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f4f7f => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x110f4fa1; continue; }
  pc = 0x110f4f83; continue;
 }
 0x110f4f83 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f4f8d); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f4fa1 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110f4fba; continue; }
  pc = 0x110f4fa7; continue;
 }
 0x110f4fa7 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  pc = 0x110f5023; continue;
 }
 0x110f4fba => {
  { cpu.sub32(cpu.esi, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x110f5050; continue; }
  pc = 0x110f4fc2; continue;
 }
 0x110f4fc2 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f4fc9); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x110f5010; continue; }
  pc = 0x110f4fd1; continue;
 }
 0x110f4fd1 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.esi, cpu.edx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x110f5010; continue; }
  pc = 0x110f4fda; continue;
 }
 0x110f4fda => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x110f4ff6; continue; }
  pc = 0x110f4fe6; continue;
 }
 0x110f4fe6 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110f4fe6; continue; }
  pc = 0x110f4ff6; continue;
 }
 0x110f4ff6 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.edi); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f5010 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x110f5023; continue;
 }
 0x110f5023 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f502a); f_11116d20(cpu);
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x110f5050; continue;
 }
 0x110f5050 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f5060(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f5060); }
 let mut pc: u32 = 0x110f5060;
 loop { match pc {
 0x110f5060 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x1118fd24u32; cpu.eax = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x2bcu32.wrapping_add(cpu.ecx); cpu.ebx = v; }
  if !cpu.zf { pc = 0x110f5094; continue; }
  pc = 0x110f5073; continue;
 }
 0x110f5073 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f507d); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f5094 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110f50b3; continue; }
  pc = 0x110f509a; continue;
 }
 0x110f509a => {
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  pc = 0x110f5133; continue;
 }
 0x110f50b3 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x1118fd24u32); }
  if cpu.zf { pc = 0x110f5163; continue; }
  pc = 0x110f50bf; continue;
 }
 0x110f50bf => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f50c6); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1118fd24u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x110f511d; continue; }
  pc = 0x110f50d1; continue;
 }
 0x110f50d1 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0x1118fd24u32); }
  if cpu.cf { pc = 0x110f511d; continue; }
  pc = 0x110f50de; continue;
 }
 0x110f50de => {
  { let v: u8 = cpu.r8(0x1118fd24u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = 0x1118fd24u32; cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x110f5104; continue; }
  pc = 0x110f50f1; continue;
 }
 0x110f50f1 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x1118fd24u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110f50f1; continue; }
  pc = 0x110f5104; continue;
 }
 0x110f5104 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f511d => {
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x110f5133; continue;
 }
 0x110f5133 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f513a); f_11116d20(cpu);
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x110f5163; continue;
 }
 0x110f5163 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f5170(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f5170); }
 let mut pc: u32 = 0x110f5170;
 loop { match pc {
 0x110f5170 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114f944u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x5cu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x2bcu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0x2bcu32.wrapping_add(cpu.ecx); cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = 0x0u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110f55e8; continue; }
  pc = 0x110f51d6; continue;
 }
 0x110f51d6 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.eax)), cpu.edi); }
  if cpu.zf { pc = 0x110f55e8; continue; }
  pc = 0x110f51df; continue;
 }
 0x110f51df => {
  { cpu.sub32(cpu.r32(0x298u32.wrapping_add(cpu.ecx)), cpu.edi); }
  if !cpu.zf { pc = 0x110f5319; continue; }
  pc = 0x110f51eb; continue;
 }
 0x110f51eb => {
  { let v: u32 = 0x1118fd24u32; cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110f5211; continue; }
  pc = 0x110f51f4; continue;
 }
 0x110f51f4 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x110f51fe); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x110f55e8; continue;
 }
 0x110f5211 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if !cpu.zf { pc = 0x110f5265; continue; }
  pc = 0x110f5218; continue;
 }
 0x110f5218 => {
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x110f5235); f_11116d20(cpu);
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x110f55e8; continue;
 }
 0x110f5265 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x1118fd24u32); }
  if cpu.zf { pc = 0x110f55e8; continue; }
  pc = 0x110f5271; continue;
 }
 0x110f5271 => {
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x110f5278); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1118fd24u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x110f52cc; continue; }
  pc = 0x110f5284; continue;
 }
 0x110f5284 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0x1118fd24u32); }
  if cpu.cf { pc = 0x110f52cc; continue; }
  pc = 0x110f5291; continue;
 }
 0x110f5291 => {
  { let v: u8 = cpu.r8(0x1118fd24u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = 0x1118fd24u32; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x110f52b8; continue; }
  pc = 0x110f52a4; continue;
 }
 0x110f52a4 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x1118fd24u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110f52a4; continue; }
  pc = 0x110f52b8; continue;
 }
 0x110f52b8 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)).wrapping_sub(cpu.edx); cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x110f55e8; continue;
 }
 0x110f52cc => {
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110f52e9); f_11116d20(cpu);
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x110f55e8; continue;
 }
 0x110f5319 => {
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.edi); }
  if cpu.zf { pc = 0x110f533f; continue; }
  pc = 0x110f5324; continue;
 }
 0x110f5324 => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.ecx)), 0x3u32); }
  if (cpu.sf != cpu.of) { pc = 0x110f533f; continue; }
  pc = 0x110f532a; continue;
 }
 0x110f532a => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x3u32; cpu.push(v); }
  cpu.push(0x110f5332); f_110288a0(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110f5339); f_1109df30(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x7cu32.wrapping_add(cpu.esp), v); }
  pc = 0x110f5353; continue;
 }
 0x110f533f => {
  { let v = 0x3u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110f534c); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x7cu32.wrapping_add(cpu.esp), v); }
  pc = 0x110f5353; continue;
 }
 0x110f5353 => {
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x110f535a); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.edi; cpu.w32(0x74u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110f5377; continue; }
  pc = 0x110f5369; continue;
 }
 0x110f5369 => {
  { let v = 0x112c4948u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110f5375); f_110a01f0(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x110f5377; continue;
 }
 0x110f5377 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.ebx | 0xffffffffu32; cpu.ebx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.ebx; cpu.w32(0x74u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x110f53c9; continue; }
  pc = 0x110f5385; continue;
 }
 0x110f5385 => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x110f538c); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u32 = 0x1u32; cpu.w32(0x74u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110f53b0; continue; }
  pc = 0x110f53a1; continue;
 }
 0x110f53a1 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x110f53ae); f_11028fc0(cpu);
  pc = 0x110f53b2; continue;
 }
 0x110f53b0 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x110f53b2; continue;
 }
 0x110f53b2 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x78u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x20u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x110f53c6); f_11028600(cpu);
  { let v: u32 = cpu.ebx | 0xffffffffu32; cpu.ebx = v; }
  pc = 0x110f53c9; continue;
 }
 0x110f53c9 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = 0x48u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110f53d7); f_1109d4a0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = 0x48u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x2u32; cpu.w32(0x78u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f53ec); f_110287d0(cpu);
  { let v: u32 = 0x48u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x74u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f53f9); f_11006f10(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110f5444; continue; }
  pc = 0x110f5400; continue;
 }
 0x110f5400 => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x110f5407); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u32 = 0x3u32; cpu.w32(0x74u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110f542b; continue; }
  pc = 0x110f541c; continue;
 }
 0x110f541c => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x110f5429); f_11028fc0(cpu);
  pc = 0x110f542d; continue;
 }
 0x110f542b => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x110f542d; continue;
 }
 0x110f542d => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x78u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x20u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x110f5441); f_11028600(cpu);
  { let v: u32 = cpu.ebx | 0xffffffffu32; cpu.ebx = v; }
  pc = 0x110f5444; continue;
 }
 0x110f5444 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0x4cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110f544e); f_1109d3d0(cpu);
  { let v: u32 = 0x48u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x4u32; cpu.w32(0x74u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  cpu.push(0x110f5463); f_110287d0(cpu);
  { let v: u32 = 0x48u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x74u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f5470); f_11006f10(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110f54b5; continue; }
  pc = 0x110f5477; continue;
 }
 0x110f5477 => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x110f547e); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.ebp, cpu.ebp); }
  { let v: u32 = 0x5u32; cpu.w32(0x74u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110f54a3; continue; }
  pc = 0x110f5493; continue;
 }
 0x110f5493 => {
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x110f54a1); f_11028fc0(cpu);
  pc = 0x110f54a5; continue;
 }
 0x110f54a3 => {
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  pc = 0x110f54a5; continue;
 }
 0x110f54a5 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x78u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x20u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x110f54b5); f_11028600(cpu);
  pc = 0x110f54b5; continue;
 }
 0x110f54b5 => {
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = 0x48u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110f54c3); f_1109d4a0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = 0x48u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x6u32; cpu.w32(0x78u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f54d8); f_110287d0(cpu);
  { let v: u32 = 0x48u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x74u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f54e5); f_11006f10(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x110f5505; continue; }
  pc = 0x110f54ec; continue;
 }
 0x110f54ec => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.ecx)), 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x110f5505; continue; }
  pc = 0x110f54f2; continue;
 }
 0x110f54f2 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x110f54fa); f_110288a0(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110f5501); f_1109daa0(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x110f5517; continue;
 }
 0x110f5505 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110f5512); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x110f5517; continue;
 }
 0x110f5517 => {
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110f5520); f_110f5a40(cpu);
  { let v: u32 = 0x30u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  cpu.push(0x110f5530); f_11009d70(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  cpu.push(0x110f554e); f_1100ba10(cpu);
  { let v: u32 = 0x3cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = 0x5u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110f555c); f_11009d70(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x30u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  cpu.push(0x110f557a); f_1100ba10(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x298u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  cpu.push(0x110f5589); f_110e8350(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x1116cdf4u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110f5598); f_110f8da0(cpu);
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0x11183368u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110f55a5); f_110f9020(cpu);
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x1118335cu32; cpu.push(v); }
  cpu.push(0x110f55b6); f_110f9020(cpu);
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1117179cu32; cpu.push(v); }
  cpu.push(0x110f55c7); f_110f9180(cpu);
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x1116b63cu32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110f55d8); f_110f9180(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x298u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  cpu.push(0x110f55e8); f_110a21f0(cpu);
  pc = 0x110f55e8; continue;
 }
 0x110f55e8 => {
  { let v: u32 = cpu.r32(0x6cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x68u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f5600(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f5600); }
 let mut pc: u32 = 0x110f5600;
 loop { match pc {
 0x110f5600 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x110f5614); f_11009d00(cpu);
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp; cpu.ebx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  if cpu.zf { pc = 0x110f566a; continue; }
  pc = 0x110f5627; continue;
 }
 0x110f5627 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110f5642); f_11116d20(cpu);
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x110f5685; continue;
 }
 0x110f566a => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f5675); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x110f5685; continue;
 }
 0x110f5685 => {
  cpu.push(0x110f568a); f_11088b50(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2c8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f56a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f56a0); }
 let mut pc: u32 = 0x110f56a0;
 loop { match pc {
 0x110f56a0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114f95bu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { cpu.sub32(cpu.r32(0x30cu32.wrapping_add(cpu.edi)), cpu.ebp); }
  if !cpu.zf { pc = 0x110f570c; continue; }
  pc = 0x110f56c6; continue;
 }
 0x110f56c6 => {
  { let v = 0x1cu32; cpu.push(v); }
  cpu.push(0x110f56cd); f_11065bd0(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.esi, cpu.ebp); }
  { let v: u32 = cpu.ebp; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110f56fc; continue; }
  pc = 0x110f56de; continue;
 }
 0x110f56de => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110f56e5); f_11065c60(cpu);
  { let v: u32 = 0x11153820u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x18u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x14u32.wrapping_add(cpu.esi), v); }
  pc = 0x110f56fe; continue;
 }
 0x110f56fc => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x110f56fe; continue;
 }
 0x110f56fe => {
  { let v: u32 = 0xffffffffu32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x30cu32.wrapping_add(cpu.edi), v); }
  pc = 0x110f570c; continue;
 }
 0x110f570c => {
  { let v: u32 = cpu.r32(0x30cu32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  cpu.push(0x110f5717); f_11051980(cpu);
  { let v: u32 = cpu.r32(0x30cu32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ebx, cpu.ebp); }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.esi = v; }
  if cpu.zf { pc = 0x110f575f; continue; }
  pc = 0x110f572e; continue;
 }
 0x110f572e => {
  { let v: u32 = 0x1a4u32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = 0x8cu32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x80u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x30cu32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  cpu.push(0x110f574e); f_11052b90(cpu);
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110f5755); f_11053960(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x110f575f; continue; }
  pc = 0x110f575b; continue;
 }
 0x110f575b => {
  { cpu.sub32(cpu.esi, cpu.ebp); }
  if !cpu.zf { pc = 0x110f572e; continue; }
  pc = 0x110f575f; continue;
 }
 0x110f575f => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f5780(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f5780); }
 let mut pc: u32 = 0x110f5780;
 loop { match pc {
 0x110f5780 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x1u32; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f57c1; continue; }
  pc = 0x110f5799; continue;
 }
 0x110f5799 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if (cpu.sf != cpu.of) { pc = 0x110f57c1; continue; }
  pc = 0x110f57a0; continue;
 }
 0x110f57a0 => {
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if (cpu.sf == cpu.of) { pc = 0x110f57b3; continue; }
  pc = 0x110f57a4; continue;
 }
 0x110f57a4 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f57b0); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f57b3; continue;
 }
 0x110f57b3 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f57bb); f_1109df30(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x110f57d8; continue;
 }
 0x110f57c1 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f57cd); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x110f57d8; continue;
 }
 0x110f57d8 => {
  { let v: u32 = 0x48u32; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x314u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xc0000000u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x318u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x2u32; cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  pc = 0x110f5802; continue;
 }
 0x110f5802 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x110f580d; continue; }
  pc = 0x110f5809; continue;
 }
 0x110f5809 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x110f5810; continue;
 }
 0x110f580d => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  pc = 0x110f5810; continue;
 }
 0x110f5810 => {
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x110f58f5; continue; }
  pc = 0x110f5818; continue;
 }
 0x110f5818 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f5854; continue; }
  pc = 0x110f581c; continue;
 }
 0x110f581c => {
  { cpu.sub32(cpu.ecx, 0x24u32); }
  if (cpu.sf != cpu.of) { pc = 0x110f5854; continue; }
  pc = 0x110f5821; continue;
 }
 0x110f5821 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if (cpu.sf != cpu.of) { pc = 0x110f5854; continue; }
  pc = 0x110f5828; continue;
 }
 0x110f5828 => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110f5830; continue; }
  pc = 0x110f582c; continue;
 }
 0x110f582c => {
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110f5844; continue; }
  pc = 0x110f5830; continue;
 }
 0x110f5830 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f583d); cpu.call(t);
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f5844; continue;
 }
 0x110f5844 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0xffffffdcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  cpu.push(0x110f5850); f_1109d800(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x110f5868; continue;
 }
 0x110f5854 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f5860); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.esi = v; }
  pc = 0x110f5868; continue;
 }
 0x110f5868 => {
  { let v = 0x111833a4u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110f5873); f_11144cc0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110f5886; continue; }
  pc = 0x110f587a; continue;
 }
 0x110f587a => {
  { let v: u32 = 0x1u32; cpu.w32(0x318u32.wrapping_add(cpu.ebp), v); }
  pc = 0x110f58e2; continue;
 }
 0x110f5886 => {
  { let v = 0x11183394u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110f5891); f_11144cc0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110f58a0; continue; }
  pc = 0x110f5898; continue;
 }
 0x110f5898 => {
  { let v: u32 = cpu.eax; cpu.w32(0x314u32.wrapping_add(cpu.ebp), v); }
  pc = 0x110f58e2; continue;
 }
 0x110f58a0 => {
  { let v = 0x11170cc4u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110f58ab); f_11144cc0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110f58b8; continue; }
  pc = 0x110f58b2; continue;
 }
 0x110f58b2 => {
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  pc = 0x110f58e2; continue;
 }
 0x110f58b8 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110f58be); f_1108a440(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v = cpu.esi; cpu.push(v); }
  if cpu.zf { pc = 0x110f58d4; continue; }
  pc = 0x110f58c6; continue;
 }
 0x110f58c6 => {
  cpu.push(0x110f58cb); f_1113a01e(cpu);
  { let v = cpu.st(0); cpu.wf32(0x1cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110f58e2; continue;
 }
 0x110f58d4 => {
  { let v = 0x11183374u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f58df); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x110f58e2; continue;
 }
 0x110f58e2 => {
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x24u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  pc = 0x110f5802; continue;
 }
 0x110f58f5 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x110f59b0; continue; }
  pc = 0x110f5901; continue;
 }
 0x110f5901 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.push(0x110f5905); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11191570u32; cpu.push(v); }
  cpu.push(0x110f5910); f_11065a20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110f59b0; continue; }
  pc = 0x110f591b; continue;
 }
 0x110f591b => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x2ccu32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110f5936; continue; }
  pc = 0x110f592d; continue;
 }
 0x110f592d => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x110f593d; continue;
 }
 0x110f5936 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  pc = 0x110f593d; continue;
 }
 0x110f593d => {
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x110f5944); f_110f56a0(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = 0x112c5b90u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x310u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x110f595a); f_110a2980(cpu);
  { let v: u32 = cpu.r32(0x318u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110f598a; continue; }
  pc = 0x110f5964; continue;
 }
 0x110f5964 => {
  { let v: u32 = cpu.r32(0x11196960u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x74u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x78u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x7cu32.wrapping_add(cpu.ebp), v); }
  pc = 0x110f598a; continue;
 }
 0x110f598a => {
  { let v: u32 = cpu.r32(0x11196960u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x68u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x6cu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x70u32.wrapping_add(cpu.ebp), v); }
  pc = 0x110f59b0; continue;
 }
 0x110f59b0 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f59c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f59c0); }
 let mut pc: u32 = 0x110f59c0;
 loop { match pc {
 0x110f59c0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x30cu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x110f5a37; continue; }
  pc = 0x110f59d0; continue;
 }
 0x110f59d0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x110f59d7); cpu.call(t);
  { let v: u32 = 0x0u32; cpu.w32(0x30cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x11196960u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x68u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x6cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x70u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x318u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x110f5a37; continue; }
  pc = 0x110f5a11; continue;
 }
 0x110f5a11 => {
  { let v: u32 = cpu.r32(0x11196960u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x74u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x78u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x7cu32.wrapping_add(cpu.esi), v); }
  pc = 0x110f5a37; continue;
 }
 0x110f5a37 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f5a40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f5a40); }
 let mut pc: u32 = 0x110f5a40;
 loop { match pc {
 0x110f5a40 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x110f5a89; continue; }
  pc = 0x110f5a50; continue;
 }
 0x110f5a50 => {
  { cpu.sub32(cpu.esi, 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x110f5a89; continue; }
  pc = 0x110f5a55; continue;
 }
 0x110f5a55 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if (cpu.sf != cpu.of) { pc = 0x110f5a89; continue; }
  pc = 0x110f5a5c; continue;
 }
 0x110f5a5c => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110f5a64; continue; }
  pc = 0x110f5a60; continue;
 }
 0x110f5a60 => {
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110f5a74; continue; }
  pc = 0x110f5a64; continue;
 }
 0x110f5a64 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f5a71); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x110f5a74; continue;
 }
 0x110f5a74 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(8)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0xffffffdcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.ecx = v; }
  cpu.push(0x110f5a83); f_1109df30(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f5a89 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f5a95); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f5aa0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f5aa0); }
 let mut pc: u32 = 0x110f5aa0;
 loop { match pc {
 0x110f5aa0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x44u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x30cu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = 0x0u32; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110f5f8f; continue; }
  pc = 0x110f5ae4; continue;
 }
 0x110f5ae4 => {
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.ecx)), 0x2u32); }
  if !cpu.zf { pc = 0x110f5b90; continue; }
  pc = 0x110f5aee; continue;
 }
 0x110f5aee => {
  { let v = (cpu.r32(0xcu32.wrapping_add(cpu.ecx)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x11153318u32); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x310u32.wrapping_add(cpu.esi)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x110f5b90; continue; }
  pc = 0x110f5b08; continue;
 }
 0x110f5b08 => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x110f5b13; continue; }
  pc = 0x110f5b0c; continue;
 }
 0x110f5b0c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x110f5b13); cpu.call(t);
  pc = 0x110f5b13; continue;
 }
 0x110f5b13 => {
  { let v: u32 = 0x0u32; cpu.w32(0x30cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x11196960u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x68u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x6cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x70u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x318u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x110f5b73; continue; }
  pc = 0x110f5b4d; continue;
 }
 0x110f5b4d => {
  { let v: u32 = cpu.r32(0x11196960u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x74u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x78u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x7cu32.wrapping_add(cpu.esi), v); }
  pc = 0x110f5b73; continue;
 }
 0x110f5b73 => {
  { let v = 0x112c5700u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x31cu32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110f5b89); f_1100bde0(cpu);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x44u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f5b90 => {
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x310u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110f5ba6); f_110523c0(cpu);
  { let v = cpu.rf32(0x111a8214u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v: u32 = 0x80u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.st(0) + cpu.rf32(0x310u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.st(0); cpu.wf32(0x310u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf32(0x11153204u32); cpu.fpush(v); }
  { let v = cpu.st(0) / cpu.rf32(0x111a8214u32); cpu.set_st(0, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x3cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x110f5c13); f_11008340(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x8u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x8u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x48u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x110f5c54); f_11008340(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x68u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x6cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x70u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x318u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110f5f7a; continue; }
  pc = 0x110f5c7f; continue;
 }
 0x110f5c7f => {
  { let v: u32 = cpu.r32(0x314u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110f5d4b; continue; }
  pc = 0x110f5c8d; continue;
 }
 0x110f5c8d => {
  { let v = cpu.rf32(0x11153204u32); cpu.fpush(v); }
  { let v = cpu.st(0) / cpu.rf32(0x111a8214u32); cpu.set_st(0, v); }
  { let v: u32 = 0x8cu32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8cu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x30u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x2cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x2cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x48u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x110f5ce8); f_11008340(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x8u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x8u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x3cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x110f5d29); f_11008340(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x74u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x78u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x7cu32.wrapping_add(cpu.esi), v); }
  pc = 0x110f5f7a; continue;
 }
 0x110f5d4b => {
  { let v = cpu.rf32(0x70u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.rf32(0x6cu32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.rf32(0x68u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(2); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(3); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(3); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(4); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0).sqrt(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.set_st(3, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.rf64(0x11153488u32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x110f5f53; continue; }
  pc = 0x110f5d7d; continue;
 }
 0x110f5d7d => {
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x6cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.rf32(0x11153204u32) / cpu.st(0); cpu.set_st(0, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x68u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x48u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  cpu.push(0x110f5dc8); f_11008340(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if cpu.zf { pc = 0x110f5e27; continue; }
  pc = 0x110f5ded; continue;
 }
 0x110f5ded => {
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if cpu.zf { pc = 0x110f5e27; continue; }
  pc = 0x110f5dfe; continue;
 }
 0x110f5dfe => {
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x110f5e1f; continue; }
  pc = 0x110f5e17; continue;
 }
 0x110f5e17 => {
  { let v = cpu.rf32(0x11153234u32); cpu.fpush(v); }
  pc = 0x110f5e8d; continue;
 }
 0x110f5e1f => {
  { let v = cpu.rf32(0x11153230u32); cpu.fpush(v); }
  pc = 0x110f5e8d; continue;
 }
 0x110f5e27 => {
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(1).atan2(cpu.st(0)); cpu.fpop(); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf64(0x11153228u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.esp), v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x110f5e56; continue; }
  pc = 0x110f5e48; continue;
 }
 0x110f5e48 => {
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x11153218u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x110f5e56; continue;
 }
 0x110f5e56 => {
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0).sqrt(); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(1).atan2(cpu.st(0)); cpu.fpop(); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf64(0x11153228u32); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x110f5e8d; continue; }
  pc = 0x110f5e87; continue;
 }
 0x110f5e87 => {
  { let v = cpu.st(0) + cpu.rf32(0x11153218u32); cpu.set_st(0, v); }
  pc = 0x110f5e8d; continue;
 }
 0x110f5e8d => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = 0x48u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110f5ea3); f_11008340(cpu);
  { let v = cpu.rf32(0x11153204u32); cpu.fpush(v); }
  { let v = cpu.st(0) / cpu.rf32(0x111a8214u32); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x8cu32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x3cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x3cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x3cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x4cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x110f5f0e); f_11008340(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x40u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  cpu.push(0x110f5f2d); f_11009350(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x74u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  cpu.push(0x110f5f4a); f_1100ba10(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x7cu32.wrapping_add(cpu.esi), v); }
  pc = 0x110f5f7a; continue;
 }
 0x110f5f53 => {
  { let v: u32 = cpu.r32(0x11196960u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x74u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  cpu.push(0x110f5f7a); f_1100ba10(cpu);
  pc = 0x110f5f7a; continue;
 }
 0x110f5f7a => {
  { let v: u32 = cpu.r32(0x111a8214u32); cpu.ecx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x112c5b90u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110f5f8f); f_11012640(cpu);
  pc = 0x110f5f8f; continue;
 }
 0x110f5f8f => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x44u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f5fa0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f5fa0); }
 let mut pc: u32 = 0x110f5fa0;
 loop { match pc {
 0x110f5fa0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f5ff9; continue; }
  pc = 0x110f5fb0; continue;
 }
 0x110f5fb0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110f5ff9; continue; }
  pc = 0x110f5fb7; continue;
 }
 0x110f5fb7 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x110f5fdf; continue; }
  pc = 0x110f5fbc; continue;
 }
 0x110f5fbc => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf == cpu.of) { pc = 0x110f5fd1; continue; }
  pc = 0x110f5fc1; continue;
 }
 0x110f5fc1 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f5fce); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f5fd1; continue;
 }
 0x110f5fd1 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f5fd9); f_1109db90(cpu);
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x110f6001; continue;
 }
 0x110f5fdf => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f5fec); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x110f6001; continue;
 }
 0x110f5ff9 => {
  { let v: u32 = 0x42f00000u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x110f6001; continue;
 }
 0x110f6001 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = 0x3f800000u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.edi.wrapping_add(0x80u32); cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  cpu.push(0x110f6030); f_1107ed70(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x24u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f6040(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f6040); }
 let mut pc: u32 = 0x110f6040;
 loop { match pc {
 0x110f6040 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x218u32.wrapping_add(cpu.eax), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f6050(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f6050); }
 let mut pc: u32 = 0x110f6050;
 loop { match pc {
 0x110f6050 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11196a74u32); cpu.push(0x110f605c); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f6070(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f6070); }
 let mut pc: u32 = 0x110f6070;
 loop { match pc {
 0x110f6070 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11196a74u32); cpu.push(0x110f607c); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f6090(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f6090); }
 let mut pc: u32 = 0x110f6090;
 loop { match pc {
 0x110f6090 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = 0x0u32; cpu.w32(0x2ccu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0xau32; cpu.w32(0xa4u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110f60ae); f_110768b0(cpu);
  { let v: u32 = 0x1116e0bcu32; cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  if cpu.zf { pc = 0x110f60d9; continue; }
  pc = 0x110f60bc; continue;
 }
 0x110f60bc => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116df74u32; cpu.push(v); }
  { let v = 0x1116e0bcu32; cpu.push(v); }
  cpu.push(0x110f60d4); f_11139d8d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  pc = 0x110f60ed; continue;
 }
 0x110f60d9 => {
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  pc = 0x110f60ed; continue;
 }
 0x110f60ed => {
  { let v: u32 = 0x68u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  cpu.push(0x110f60f5); f_1100ba10(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = 0x2000001u32; cpu.w32(0x2b8u32.wrapping_add(cpu.edx), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f6110(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f6110); }
 let mut pc: u32 = 0x110f6110;
 loop { match pc {
 0x110f6110 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114f9acu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x30u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x2ccu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x3u32; cpu.w32(0xa4u32.wrapping_add(cpu.ebp), v); }
  { let v = 0x50u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x2b8u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x110f6154); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.esi); }
  { let v: u32 = cpu.esi; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110f6177; continue; }
  pc = 0x110f6163; continue;
 }
 0x110f6163 => {
  { let v = 0x11193ac0u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110f616f); f_110a01f0(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x110f617d; continue;
 }
 0x110f6177 => {
  { let v: u32 = cpu.esi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.ebx = v; }
  pc = 0x110f617d; continue;
 }
 0x110f617d => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if !cpu.zf { pc = 0x110f62ad; continue; }
  pc = 0x110f6190; continue;
 }
 0x110f6190 => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x110f6197); f_11139d50(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x110f61a8; continue; }
  pc = 0x110f619e; continue;
 }
 0x110f619e => {
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x110f61a8; continue;
 }
 0x110f61a8 => {
  { let v: u32 = cpu.esi; cpu.w32(0x20u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ebp = v; }
  { cpu.and32(cpu.ebp, cpu.ebp); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x1u32; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  if !cpu.zf { pc = 0x110f6217; continue; }
  pc = 0x110f61c0; continue;
 }
 0x110f61c0 => {
  { let v = 0x28u32; cpu.push(v); }
  cpu.push(0x110f61c7); f_11139d50(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x2u32; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110f6206; continue; }
  pc = 0x110f61da; continue;
 }
 0x110f61da => {
  { let v = 0x11006f10u32; cpu.push(v); }
  { let v = 0x1100d6a0u32; cpu.push(v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax); cpu.edi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x24u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x1u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x110f61f7); f_11139ec9(cpu);
  { let v: u32 = 0xffffffffu32; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x110f62a7; continue;
 }
 0x110f6206 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x110f62a7; continue;
 }
 0x110f6217 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110f6222; continue; }
  pc = 0x110f621f; continue;
 }
 0x110f621f => {
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x110f6222; continue;
 }
 0x110f6222 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110f6235); f_11139d50(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x3u32; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110f6264; continue; }
  pc = 0x110f6248; continue;
 }
 0x110f6248 => {
  { let v = 0x11006f10u32; cpu.push(v); }
  { let v = 0x1100d6a0u32; cpu.push(v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax); cpu.ebx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x24u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x110f6260); f_11139ec9(cpu);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  pc = 0x110f6266; continue;
 }
 0x110f6264 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x110f6266; continue;
 }
 0x110f6266 => {
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110f6295; continue; }
  pc = 0x110f6279; continue;
 }
 0x110f6279 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x110f627b; continue;
 }
 0x110f627b => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ebp.wrapping_mul(1)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  cpu.push(0x110f628a); f_11028e20(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x24u32); cpu.edi = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f627b; continue; }
  pc = 0x110f6295; continue;
 }
 0x110f6295 => {
  { cpu.and32(cpu.ebp, cpu.ebp); }
  if cpu.zf { pc = 0x110f62a3; continue; }
  pc = 0x110f6299; continue;
 }
 0x110f6299 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = 0x3u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x110f62a3); cpu.call(t);
  pc = 0x110f62a3; continue;
 }
 0x110f62a3 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  pc = 0x110f62a7; continue;
 }
 0x110f62a7 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x110f62ad; continue;
 }
 0x110f62ad => {
  { let v: u32 = 0x18u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110f62ba); f_1109d3d0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = 0x4u32; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), cpu.esi); }
  if !cpu.zf { pc = 0x110f62d2; continue; }
  pc = 0x110f62c9; continue;
 }
 0x110f62c9 => {
  { let v = 0xau32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110f62d2); f_11028600(cpu);
  pc = 0x110f62d2; continue;
 }
 0x110f62d2 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if !cpu.zf { pc = 0x110f62e7; continue; }
  pc = 0x110f62dc; continue;
 }
 0x110f62dc => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110f62e7); f_11028600(cpu);
  pc = 0x110f62e7; continue;
 }
 0x110f62e7 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = cpu.r16(0x24u32.wrapping_add(cpu.esp)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = cpu.r16(0x26u32.wrapping_add(cpu.esp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0xau32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110f6318); f_110021e0(cpu);
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  cpu.push(0x110f6339); f_1100ba10(cpu);
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x5u32; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x110f636b; continue; }
  pc = 0x110f635e; continue;
 }
 0x110f635e => {
  cpu.push(0x110f6363); f_11006d80(cpu);
  { let v: u32 = 0x0u32; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  pc = 0x110f636b; continue;
 }
 0x110f636b => {
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f637c); f_11065c90(cpu);
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x110f6388); f_110a26b0(cpu);
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x3cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f63a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f63a0); }
 let mut pc: u32 = 0x110f63a0;
 loop { match pc {
 0x110f63a0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f63f1; continue; }
  pc = 0x110f63b8; continue;
 }
 0x110f63b8 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f63f1; continue; }
  pc = 0x110f63bf; continue;
 }
 0x110f63bf => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f63d2; continue; }
  pc = 0x110f63c3; continue;
 }
 0x110f63c3 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f63cf); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f63d2; continue;
 }
 0x110f63d2 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110f63df); f_1109dc90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  pc = 0x110f6419; continue;
 }
 0x110f63f1 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110f63fd); f_110a18f0(cpu);
  { let v: u32 = cpu.r32(0x11196960u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x110f6419; continue;
 }
 0x110f6419 => {
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x68u32.wrapping_add(cpu.edi)); cpu.set_st(0, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x68u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x6cu32.wrapping_add(cpu.edi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x6cu32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x70u32.wrapping_add(cpu.edi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x70u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f6450(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f6450); }
 let mut pc: u32 = 0x110f6450;
 loop { match pc {
 0x110f6450 => {
  cpu.push(0x110f6455); f_110f6460(cpu);
  pc = 0x110f6490; continue;
 }
 0x110f6490 => {
  { let v = 0x110f64a0u32; cpu.push(v); }
  cpu.push(0x110f649a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f6460(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f6460); }
 let mut pc: u32 = 0x110f6460;
 loop { match pc {
 0x110f6460 => {
  { let v = 0x111833b4u32; cpu.push(v); }
  { let v = 0x1116b9dcu32; cpu.push(v); }
  { let v = 0x1116b27cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116b9d4u32; cpu.push(v); }
  { let v: u32 = 0x112c60c0u32; cpu.ecx = v; }
  cpu.push(0x110f6480); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f64a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f64a0); }
 let mut pc: u32 = 0x110f64a0;
 loop { match pc {
 0x110f64a0 => {
  { let v: u32 = 0x112c60c0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f64b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f64b0); }
 let mut pc: u32 = 0x110f64b0;
 loop { match pc {
 0x110f64b0 => {
  cpu.push(0x110f64b5); f_110f64c0(cpu);
  pc = 0x110f64f0; continue;
 }
 0x110f64f0 => {
  { let v = 0x110f6500u32; cpu.push(v); }
  cpu.push(0x110f64fa); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f64c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f64c0); }
 let mut pc: u32 = 0x110f64c0;
 loop { match pc {
 0x110f64c0 => {
  { let v = 0x111833e4u32; cpu.push(v); }
  { let v = 0x1116b9dcu32; cpu.push(v); }
  { let v = 0x1116b27cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x111833d8u32; cpu.push(v); }
  { let v: u32 = 0x112c5610u32; cpu.ecx = v; }
  cpu.push(0x110f64e0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f6500(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f6500); }
 let mut pc: u32 = 0x110f6500;
 loop { match pc {
 0x110f6500 => {
  { let v: u32 = 0x112c5610u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f6510(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f6510); }
 let mut pc: u32 = 0x110f6510;
 loop { match pc {
 0x110f6510 => {
  cpu.push(0x110f6515); f_110f6520(cpu);
  pc = 0x110f6550; continue;
 }
 0x110f6550 => {
  { let v = 0x110f6560u32; cpu.push(v); }
  cpu.push(0x110f655a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f6520(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f6520); }
 let mut pc: u32 = 0x110f6520;
 loop { match pc {
 0x110f6520 => {
  { let v = 0x320u32; cpu.push(v); }
  { let v = 0x110f6580u32; cpu.push(v); }
  { let v = 0x11182538u32; cpu.push(v); }
  { let v = 0x1116ff34u32; cpu.push(v); }
  { let v = 0x1118342cu32; cpu.push(v); }
  { let v = 0x11183420u32; cpu.push(v); }
  { let v: u32 = 0x112c55e0u32; cpu.ecx = v; }
  cpu.push(0x110f6548); f_110656a0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f6560(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f6560); }
 let mut pc: u32 = 0x110f6560;
 loop { match pc {
 0x11065790 => {
  { let v: u32 = cpu.r32(0x11192ad8u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x110657da; continue; }
  pc = 0x1106579c; continue;
 }
 0x1106579c => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x28u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x24u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x11192ad8u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.zf { pc = 0x110657da; continue; }
  pc = 0x110657c1; continue;
 }
 0x110657c1 => {
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.eax)), cpu.esi); }
  if !cpu.zf { pc = 0x110657d3; continue; }
  pc = 0x110657c6; continue;
 }
 0x110657c6 => {
  { let v: u32 = 0x0u32; cpu.w32(0x20u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x11192ad8u32); cpu.ecx = v; }
  pc = 0x110657d3; continue;
 }
 0x110657d3 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.zf { pc = 0x110657c1; continue; }
  pc = 0x110657da; continue;
 }
 0x110657da => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110657f1; continue; }
  pc = 0x110657e1; continue;
 }
 0x110657e1 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110657e7); f_111398cf(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  pc = 0x110657f1; continue;
 }
 0x110657f1 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110f6560 => {
  { let v: u8 = cpu.r8(0x112c52b8u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110f657e; continue; }
  pc = 0x110f656c; continue;
 }
 0x110f656c => {
  { let v: u8 = (cpu.ecx as u8) | (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x112c52b8u32, v); }
  { let v: u32 = 0x112c55e0u32; cpu.ecx = v; }
  pc = 0x11065790; continue;
 }
 0x110f657e => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f6580(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f6580); }
 let mut pc: u32 = 0x110f6580;
 loop { match pc {
 0x110f6580 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114f9cbu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x320u32; cpu.push(v); }
  cpu.push(0x110f65a0); f_11065bd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110f65c9; continue; }
  pc = 0x110f65b3; continue;
 }
 0x110f65b3 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110f65ba); f_110f65f0(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110f65c9 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f65e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f65e0); }
 let mut pc: u32 = 0x110f65e0;
 loop { match pc {
 0x110f65e0 => {
  { let v: u32 = 0x112c55e0u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f65f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f65f0); }
 let mut pc: u32 = 0x110f65f0;
 loop { match pc {
 0x110f65f0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x110f65f8); f_110f00d0(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x111568f0u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f6610(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f6610); }
 let mut pc: u32 = 0x110f6610;
 loop { match pc {
 0x110f6610 => {
  f_110f0460(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f6620(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f6620); }
 let mut pc: u32 = 0x110f6620;
 loop { match pc {
 0x110f6620 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110f662d); f_110f0f10(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xb8u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x11196aa4u32); cpu.push(0x110f663d); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110f66c2; continue; }
  pc = 0x110f6644; continue;
 }
 0x110f6644 => {
  { let v = cpu.rf32(0x34u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.rf32(0x30u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.rf32(0x2cu32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v: u32 = 0x2cu32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(2); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(3); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(3); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(4); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0).sqrt(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.set_st(3, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if cpu.zf { pc = 0x110f66c2; continue; }
  pc = 0x110f6675; continue;
 }
 0x110f6675 => {
  { let v = cpu.rf32(0x40u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.rf32(0x3cu32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.rf32(0x38u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v: u32 = 0x38u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(2); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(3); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(3); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(4); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0).sqrt(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.set_st(3, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if cpu.zf { pc = 0x110f66c2; continue; }
  pc = 0x110f66a6; continue;
 }
 0x110f66a6 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1a4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xb8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x11196ac0u32); cpu.push(0x110f66bf); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  pc = 0x110f66c2; continue;
 }
 0x110f66c2 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f66d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f66d0); }
 let mut pc: u32 = 0x110f66d0;
 loop { match pc {
 0x110f66d0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f670b; continue; }
  pc = 0x110f66e5; continue;
 }
 0x110f66e5 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f670b; continue; }
  pc = 0x110f66ec; continue;
 }
 0x110f66ec => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f66ff; continue; }
  pc = 0x110f66f0; continue;
 }
 0x110f66f0 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f66fc); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f66ff; continue;
 }
 0x110f66ff => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f6707); f_1109d800(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x110f671f; continue;
 }
 0x110f670b => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f6717); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.esi = v; }
  pc = 0x110f671f; continue;
 }
 0x110f671f => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f676a; continue; }
  pc = 0x110f6723; continue;
 }
 0x110f6723 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if cpu.zf { pc = 0x110f676a; continue; }
  pc = 0x110f6731; continue;
 }
 0x110f6731 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xb8u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x11196aa4u32); cpu.push(0x110f6741); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110f676a; continue; }
  pc = 0x110f6748; continue;
 }
 0x110f6748 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xb8u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11196ac8u32); cpu.push(0x110f6759); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f676a; continue; }
  pc = 0x110f6760; continue;
 }
 0x110f6760 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f676a); f_1102a510(cpu);
  pc = 0x110f676a; continue;
 }
 0x110f676a => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f6770(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f6770); }
 let mut pc: u32 = 0x110f6770;
 loop { match pc {
 0x110f6770 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f67ab; continue; }
  pc = 0x110f6785; continue;
 }
 0x110f6785 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f67ab; continue; }
  pc = 0x110f678c; continue;
 }
 0x110f678c => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f679f; continue; }
  pc = 0x110f6790; continue;
 }
 0x110f6790 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f679c); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f679f; continue;
 }
 0x110f679f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f67a7); f_1109d800(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x110f67bf; continue;
 }
 0x110f67ab => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f67b7); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.esi = v; }
  pc = 0x110f67bf; continue;
 }
 0x110f67bf => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f67f7; continue; }
  pc = 0x110f67c3; continue;
 }
 0x110f67c3 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if cpu.zf { pc = 0x110f67f7; continue; }
  pc = 0x110f67d1; continue;
 }
 0x110f67d1 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xb8u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x11196aa4u32); cpu.push(0x110f67e1); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110f67f7; continue; }
  pc = 0x110f67e8; continue;
 }
 0x110f67e8 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x11190058u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f67f7); f_11027620(cpu);
  pc = 0x110f67f7; continue;
 }
 0x110f67f7 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f6800(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f6800); }
 let mut pc: u32 = 0x110f6800;
 loop { match pc {
 0x110f6800 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  if cpu.zf { pc = 0x110f6875; continue; }
  pc = 0x110f6818; continue;
 }
 0x110f6818 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f6875; continue; }
  pc = 0x110f681f; continue;
 }
 0x110f681f => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f6832; continue; }
  pc = 0x110f6823; continue;
 }
 0x110f6823 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f682f); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f6832; continue;
 }
 0x110f6832 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x110f683a); f_1109db90(cpu);
  { let a = cpu.st(0); let b = cpu.rf32(0x1115324cu32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if cpu.zf { pc = 0x110f68d7; continue; }
  pc = 0x110f684b; continue;
 }
 0x110f684b => {
  { let v: u32 = cpu.ebx; cpu.w32(0x2f4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x2f8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x42b40000u32; cpu.w32(0x2fcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0xc2b40000u32; cpu.w32(0x13cu32.wrapping_add(cpu.esi), v); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u32 = cpu.ebx; cpu.w32(0x140u32.wrapping_add(cpu.esi), v); }
  pc = 0x110f68a8; continue;
 }
 0x110f6875 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x110f6881); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x110f688a; continue;
 }
 0x110f688a => {
  { let v = cpu.st(0); cpu.wf32(0x2f8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x2f4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x2fcu32.wrapping_add(cpu.esi), v); }
  { let v = cpu.st(0); cpu.wf32(0x140u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.ebx; cpu.w32(0x13cu32.wrapping_add(cpu.esi), v); }
  pc = 0x110f68a8; continue;
 }
 0x110f68a8 => {
  { let v: u32 = cpu.sub32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x144u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x13cu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x140u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x38u32.wrapping_add(cpu.eax)); cpu.push(0x110f68d0); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f68d7 => {
  { let a = cpu.st(0); let b = cpu.rf32(0x11153350u32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if cpu.zf { pc = 0x110f688a; continue; }
  pc = 0x110f68e4; continue;
 }
 0x110f68e4 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x2f4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x2f8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0xc2b40000u32; cpu.w32(0x2fcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x42b40000u32; cpu.w32(0x13cu32.wrapping_add(cpu.esi), v); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u32 = cpu.ebx; cpu.w32(0x140u32.wrapping_add(cpu.esi), v); }
  pc = 0x110f68a8; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f6910(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f6910); }
 let mut pc: u32 = 0x110f6910;
 loop { match pc {
 0x110f6910 => {
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f6922); f_110768b0(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x1acu32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u8 = (cpu.edx as u8) | 0x80u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx; cpu.w32(0x1acu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x264u32.wrapping_add(cpu.eax)), cpu.ebx); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x110f694a; continue; }
  pc = 0x110f6944; continue;
 }
 0x110f6944 => {
  { let v: u32 = cpu.r32(0x1f8u32.wrapping_add(cpu.eax)) | cpu.ebx; cpu.w32(0x1f8u32.wrapping_add(cpu.eax), v); }
  pc = 0x110f694a; continue;
 }
 0x110f694a => {
  { let v: u32 = cpu.r32(0x111a53f0u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x110f696e; continue; }
  pc = 0x110f6956; continue;
 }
 0x110f6956 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x111a8750u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110f6966); f_11012640(cpu);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f696e => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x110f69a2; continue; }
  pc = 0x110f697a; continue;
 }
 0x110f697a => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if (cpu.sf != cpu.of) { pc = 0x110f69a2; continue; }
  pc = 0x110f6981; continue;
 }
 0x110f6981 => {
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if (cpu.sf == cpu.of) { pc = 0x110f6994; continue; }
  pc = 0x110f6985; continue;
 }
 0x110f6985 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f6991); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f6994; continue;
 }
 0x110f6994 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110f699c); f_1109daa0(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  pc = 0x110f69b9; continue;
 }
 0x110f69a2 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110f69ae); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  pc = 0x110f69b9; continue;
 }
 0x110f69b9 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x110f69ee; continue; }
  pc = 0x110f69c5; continue;
 }
 0x110f69c5 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f69ee; continue; }
  pc = 0x110f69cc; continue;
 }
 0x110f69cc => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f69df; continue; }
  pc = 0x110f69d0; continue;
 }
 0x110f69d0 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f69dc); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f69df; continue;
 }
 0x110f69df => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x24u32); cpu.ecx = v; }
  cpu.push(0x110f69ea); f_1109daa0(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x110f69ff; continue;
 }
 0x110f69ee => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110f69fa); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x110f69ff; continue;
 }
 0x110f69ff => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x110f6a34; continue; }
  pc = 0x110f6a06; continue;
 }
 0x110f6a06 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x3u32); }
  if (cpu.sf != cpu.of) { pc = 0x110f6a34; continue; }
  pc = 0x110f6a0e; continue;
 }
 0x110f6a0e => {
  { cpu.sub32(cpu.eax, 0x3u32); }
  if (cpu.sf == cpu.of) { pc = 0x110f6a23; continue; }
  pc = 0x110f6a13; continue;
 }
 0x110f6a13 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f6a20); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f6a23; continue;
 }
 0x110f6a23 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x48u32); cpu.ecx = v; }
  cpu.push(0x110f6a2e); f_1109db90(cpu);
  { let v = cpu.st(0); cpu.wf32(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x110f6a4c; continue;
 }
 0x110f6a34 => {
  { let v = 0x3u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110f6a41); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  pc = 0x110f6a4c; continue;
 }
 0x110f6a4c => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.neg32(cpu.ebx); cpu.ebx = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110f6aa1; continue; }
  pc = 0x110f6a59; continue;
 }
 0x110f6a59 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x3u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110f6aa1; continue; }
  pc = 0x110f6a61; continue;
 }
 0x110f6a61 => {
  { cpu.sub32(cpu.eax, 0x4u32); }
  if (cpu.sf != cpu.of) { pc = 0x110f6a89; continue; }
  pc = 0x110f6a66; continue;
 }
 0x110f6a66 => {
  { cpu.sub32(cpu.eax, 0x4u32); }
  if (cpu.sf == cpu.of) { pc = 0x110f6a7b; continue; }
  pc = 0x110f6a6b; continue;
 }
 0x110f6a6b => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f6a78); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f6a7b; continue;
 }
 0x110f6a7b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x6cu32); cpu.ecx = v; }
  cpu.push(0x110f6a86); f_1109d800(cpu);
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x110f6aa3; continue;
 }
 0x110f6a89 => {
  { let v = 0x4u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110f6a96); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x110f6aa3; continue;
 }
 0x110f6aa1 => {
  { let v = 0x0u32; cpu.push(v); }
  pc = 0x110f6aa3; continue;
 }
 0x110f6aa3 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = (cpu.r32(0x18u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110f6abf); f_110c2330(cpu);
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x111a8750u32; cpu.push(v); }
  cpu.push(0x110f6ad4); f_11012640(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f6ae0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f6ae0); }
 let mut pc: u32 = 0x110f6ae0;
 loop { match pc {
 0x110f6ae0 => {
  cpu.push(0x110f6ae5); f_110f6af0(cpu);
  pc = 0x110f6b20; continue;
 }
 0x110f6b20 => {
  { let v = 0x110f6b30u32; cpu.push(v); }
  cpu.push(0x110f6b2a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f6af0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f6af0); }
 let mut pc: u32 = 0x110f6af0;
 loop { match pc {
 0x110f6af0 => {
  { let v = 0x320u32; cpu.push(v); }
  { let v = 0x110f6b50u32; cpu.push(v); }
  { let v = 0x11182568u32; cpu.push(v); }
  { let v = 0x1116ff34u32; cpu.push(v); }
  { let v = 0x1118344cu32; cpu.push(v); }
  { let v = 0x1118343cu32; cpu.push(v); }
  { let v: u32 = 0x112c5a70u32; cpu.ecx = v; }
  cpu.push(0x110f6b18); f_110656a0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f6b30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f6b30); }
 let mut pc: u32 = 0x110f6b30;
 loop { match pc {
 0x11065790 => {
  { let v: u32 = cpu.r32(0x11192ad8u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x110657da; continue; }
  pc = 0x1106579c; continue;
 }
 0x1106579c => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x28u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x24u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x11192ad8u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.zf { pc = 0x110657da; continue; }
  pc = 0x110657c1; continue;
 }
 0x110657c1 => {
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.eax)), cpu.esi); }
  if !cpu.zf { pc = 0x110657d3; continue; }
  pc = 0x110657c6; continue;
 }
 0x110657c6 => {
  { let v: u32 = 0x0u32; cpu.w32(0x20u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x11192ad8u32); cpu.ecx = v; }
  pc = 0x110657d3; continue;
 }
 0x110657d3 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.zf { pc = 0x110657c1; continue; }
  pc = 0x110657da; continue;
 }
 0x110657da => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110657f1; continue; }
  pc = 0x110657e1; continue;
 }
 0x110657e1 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110657e7); f_111398cf(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  pc = 0x110657f1; continue;
 }
 0x110657f1 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110f6b30 => {
  { let v: u8 = cpu.r8(0x112c52bau32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110f6b4e; continue; }
  pc = 0x110f6b3c; continue;
 }
 0x110f6b3c => {
  { let v: u8 = (cpu.ecx as u8) | (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x112c52bau32, v); }
  { let v: u32 = 0x112c5a70u32; cpu.ecx = v; }
  pc = 0x11065790; continue;
 }
 0x110f6b4e => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f6b50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f6b50); }
 let mut pc: u32 = 0x110f6b50;
 loop { match pc {
 0x110f6b50 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114f9ebu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x320u32; cpu.push(v); }
  cpu.push(0x110f6b70); f_11065bd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110f6b99; continue; }
  pc = 0x110f6b83; continue;
 }
 0x110f6b83 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110f6b8a); f_110f6bc0(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110f6b99 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f6bb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f6bb0); }
 let mut pc: u32 = 0x110f6bb0;
 loop { match pc {
 0x110f6bb0 => {
  { let v: u32 = 0x112c5a70u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f6bc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f6bc0); }
 let mut pc: u32 = 0x110f6bc0;
 loop { match pc {
 0x110f6bc0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114fa08u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f6be2); f_110f00d0(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x11156970u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x218u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f6bff); f_110768b0(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f6c20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f6c20); }
 let mut pc: u32 = 0x110f6c20;
 loop { match pc {
 0x110f6c20 => {
  cpu.push(0x110f6c25); f_110f6c30(cpu);
  pc = 0x110f6c60; continue;
 }
 0x110f6c60 => {
  { let v = 0x110f6c70u32; cpu.push(v); }
  cpu.push(0x110f6c6a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f6c30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f6c30); }
 let mut pc: u32 = 0x110f6c30;
 loop { match pc {
 0x110f6c30 => {
  { let v = 0x320u32; cpu.push(v); }
  { let v = 0x110f6c90u32; cpu.push(v); }
  { let v = 0x112c66e0u32; cpu.push(v); }
  { let v = 0x1116ff34u32; cpu.push(v); }
  { let v = 0x1118346cu32; cpu.push(v); }
  { let v = 0x1118345cu32; cpu.push(v); }
  { let v: u32 = 0x112c6250u32; cpu.ecx = v; }
  cpu.push(0x110f6c58); f_110656a0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f6c70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f6c70); }
 let mut pc: u32 = 0x110f6c70;
 loop { match pc {
 0x11065790 => {
  { let v: u32 = cpu.r32(0x11192ad8u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x110657da; continue; }
  pc = 0x1106579c; continue;
 }
 0x1106579c => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x28u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x24u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x11192ad8u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.zf { pc = 0x110657da; continue; }
  pc = 0x110657c1; continue;
 }
 0x110657c1 => {
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.eax)), cpu.esi); }
  if !cpu.zf { pc = 0x110657d3; continue; }
  pc = 0x110657c6; continue;
 }
 0x110657c6 => {
  { let v: u32 = 0x0u32; cpu.w32(0x20u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x11192ad8u32); cpu.ecx = v; }
  pc = 0x110657d3; continue;
 }
 0x110657d3 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.zf { pc = 0x110657c1; continue; }
  pc = 0x110657da; continue;
 }
 0x110657da => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110657f1; continue; }
  pc = 0x110657e1; continue;
 }
 0x110657e1 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110657e7); f_111398cf(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  pc = 0x110657f1; continue;
 }
 0x110657f1 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110f6c70 => {
  { let v: u8 = cpu.r8(0x112c52b9u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110f6c8e; continue; }
  pc = 0x110f6c7c; continue;
 }
 0x110f6c7c => {
  { let v: u8 = (cpu.ecx as u8) | (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x112c52b9u32, v); }
  { let v: u32 = 0x112c6250u32; cpu.ecx = v; }
  pc = 0x11065790; continue;
 }
 0x110f6c8e => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f6c90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f6c90); }
 let mut pc: u32 = 0x110f6c90;
 loop { match pc {
 0x110f6c90 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114fa2bu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x320u32; cpu.push(v); }
  cpu.push(0x110f6cb0); f_11065bd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110f6cd9; continue; }
  pc = 0x110f6cc3; continue;
 }
 0x110f6cc3 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110f6cca); f_110f6d00(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110f6cd9 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f6cf0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f6cf0); }
 let mut pc: u32 = 0x110f6cf0;
 loop { match pc {
 0x110f6cf0 => {
  { let v: u32 = 0x112c6250u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f6d00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f6d00); }
 let mut pc: u32 = 0x110f6d00;
 loop { match pc {
 0x110f6d00 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114fa48u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f6d22); f_110f00d0(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x111569f0u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1acu32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u8 = ((cpu.edx >> 8) as u8) | 0x20u8; cpu.edx = (cpu.edx & 0xffff00ff) | ((v as u32) << 8); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x1acu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x218u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110f6d51); f_110768b0(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f6d70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f6d70); }
 let mut pc: u32 = 0x110f6d70;
 loop { match pc {
 0x110f6d70 => {
  cpu.push(0x110f6d75); f_110f6d80(cpu);
  pc = 0x110f6db0; continue;
 }
 0x110f6db0 => {
  { let v = 0x110f6dc0u32; cpu.push(v); }
  cpu.push(0x110f6dba); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f6d80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f6d80); }
 let mut pc: u32 = 0x110f6d80;
 loop { match pc {
 0x110f6d80 => {
  { let v = 0x11183604u32; cpu.push(v); }
  { let v = 0x111835f0u32; cpu.push(v); }
  { let v = 0x1116b27cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x111835e8u32; cpu.push(v); }
  { let v: u32 = 0x112c6a40u32; cpu.ecx = v; }
  cpu.push(0x110f6da0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f6dc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f6dc0); }
 let mut pc: u32 = 0x110f6dc0;
 loop { match pc {
 0x110f6dc0 => {
  { let v: u32 = 0x112c6a40u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f6dd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f6dd0); }
 let mut pc: u32 = 0x110f6dd0;
 loop { match pc {
 0x110f6dd0 => {
  cpu.push(0x110f6dd5); f_110f6de0(cpu);
  pc = 0x110f6e10; continue;
 }
 0x110f6e10 => {
  { let v = 0x110f6e20u32; cpu.push(v); }
  cpu.push(0x110f6e1a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f6de0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f6de0); }
 let mut pc: u32 = 0x110f6de0;
 loop { match pc {
 0x110f6de0 => {
  { let v = 0x11183658u32; cpu.push(v); }
  { let v = 0x11183644u32; cpu.push(v); }
  { let v = 0x1116c084u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11183638u32; cpu.push(v); }
  { let v: u32 = 0x112c6ea0u32; cpu.ecx = v; }
  cpu.push(0x110f6e00); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f6e20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f6e20); }
 let mut pc: u32 = 0x110f6e20;
 loop { match pc {
 0x110f6e20 => {
  { let v: u32 = 0x112c6ea0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f6e30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f6e30); }
 let mut pc: u32 = 0x110f6e30;
 loop { match pc {
 0x110f6e30 => {
  cpu.push(0x110f6e35); f_110f6e40(cpu);
  pc = 0x110f6e70; continue;
 }
 0x110f6e70 => {
  { let v = 0x110f6e80u32; cpu.push(v); }
  cpu.push(0x110f6e7a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f6e40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f6e40); }
 let mut pc: u32 = 0x110f6e40;
 loop { match pc {
 0x110f6e40 => {
  { let v = 0x111836acu32; cpu.push(v); }
  { let v = 0x1118369cu32; cpu.push(v); }
  { let v = 0x1116b004u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11183690u32; cpu.push(v); }
  { let v: u32 = 0x112c7170u32; cpu.ecx = v; }
  cpu.push(0x110f6e60); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f6e80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f6e80); }
 let mut pc: u32 = 0x110f6e80;
 loop { match pc {
 0x110f6e80 => {
  { let v: u32 = 0x112c7170u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f6e90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f6e90); }
 let mut pc: u32 = 0x110f6e90;
 loop { match pc {
 0x110f6e90 => {
  cpu.push(0x110f6e95); f_110f6ea0(cpu);
  pc = 0x110f6ed0; continue;
 }
 0x110f6ed0 => {
  { let v = 0x110f6ee0u32; cpu.push(v); }
  cpu.push(0x110f6eda); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f6ea0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f6ea0); }
 let mut pc: u32 = 0x110f6ea0;
 loop { match pc {
 0x110f6ea0 => {
  { let v = 0x111836ecu32; cpu.push(v); }
  { let v = 0x111836e0u32; cpu.push(v); }
  { let v = 0x1116b27cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116f314u32; cpu.push(v); }
  { let v: u32 = 0x112c7420u32; cpu.ecx = v; }
  cpu.push(0x110f6ec0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f6ee0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f6ee0); }
 let mut pc: u32 = 0x110f6ee0;
 loop { match pc {
 0x110f6ee0 => {
  { let v: u32 = 0x112c7420u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f6ef0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f6ef0); }
 let mut pc: u32 = 0x110f6ef0;
 loop { match pc {
 0x110f6ef0 => {
  cpu.push(0x110f6ef5); f_110f6f00(cpu);
  pc = 0x110f6f30; continue;
 }
 0x110f6f30 => {
  { let v = 0x110f6f40u32; cpu.push(v); }
  cpu.push(0x110f6f3a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f6f00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f6f00); }
 let mut pc: u32 = 0x110f6f00;
 loop { match pc {
 0x110f6f00 => {
  { let v = 0x11183738u32; cpu.push(v); }
  { let v = 0x1118372cu32; cpu.push(v); }
  { let v = 0x1116b004u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11183720u32; cpu.push(v); }
  { let v: u32 = 0x112c7470u32; cpu.ecx = v; }
  cpu.push(0x110f6f20); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f6f40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f6f40); }
 let mut pc: u32 = 0x110f6f40;
 loop { match pc {
 0x110f6f40 => {
  { let v: u32 = 0x112c7470u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f6f50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f6f50); }
 let mut pc: u32 = 0x110f6f50;
 loop { match pc {
 0x110f6f50 => {
  cpu.push(0x110f6f55); f_110f6f60(cpu);
  pc = 0x110f6f90; continue;
 }
 0x110f6f90 => {
  { let v = 0x110f6fa0u32; cpu.push(v); }
  cpu.push(0x110f6f9a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f6f60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f6f60); }
 let mut pc: u32 = 0x110f6f60;
 loop { match pc {
 0x110f6f60 => {
  { let v = 0x11183770u32; cpu.push(v); }
  { let v = 0x11183768u32; cpu.push(v); }
  { let v = 0x1116c084u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1118375cu32; cpu.push(v); }
  { let v: u32 = 0x112c6950u32; cpu.ecx = v; }
  cpu.push(0x110f6f80); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f6fa0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f6fa0); }
 let mut pc: u32 = 0x110f6fa0;
 loop { match pc {
 0x110f6fa0 => {
  { let v: u32 = 0x112c6950u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f6fb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f6fb0); }
 let mut pc: u32 = 0x110f6fb0;
 loop { match pc {
 0x110f6fb0 => {
  cpu.push(0x110f6fb5); f_110f6fc0(cpu);
  pc = 0x110f6ff0; continue;
 }
 0x110f6ff0 => {
  { let v = 0x110f7000u32; cpu.push(v); }
  cpu.push(0x110f6ffa); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f6fc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f6fc0); }
 let mut pc: u32 = 0x110f6fc0;
 loop { match pc {
 0x110f6fc0 => {
  { let v = 0x111837a4u32; cpu.push(v); }
  { let v = 0x1116b610u32; cpu.push(v); }
  { let v = 0x1116b60cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11183798u32; cpu.push(v); }
  { let v: u32 = 0x112c7120u32; cpu.ecx = v; }
  cpu.push(0x110f6fe0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7000(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7000); }
 let mut pc: u32 = 0x110f7000;
 loop { match pc {
 0x110f7000 => {
  { let v: u32 = 0x112c7120u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7010(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7010); }
 let mut pc: u32 = 0x110f7010;
 loop { match pc {
 0x110f7010 => {
  cpu.push(0x110f7015); f_110f7020(cpu);
  pc = 0x110f7050; continue;
 }
 0x110f7050 => {
  { let v = 0x110f7060u32; cpu.push(v); }
  cpu.push(0x110f705a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7020(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7020); }
 let mut pc: u32 = 0x110f7020;
 loop { match pc {
 0x110f7020 => {
  { let v = 0x111837d8u32; cpu.push(v); }
  { let v = 0x1116fc60u32; cpu.push(v); }
  { let v = 0x1116b004u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x111837d4u32; cpu.push(v); }
  { let v: u32 = 0x112c6e50u32; cpu.ecx = v; }
  cpu.push(0x110f7040); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7060(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7060); }
 let mut pc: u32 = 0x110f7060;
 loop { match pc {
 0x110f7060 => {
  { let v: u32 = 0x112c6e50u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7070(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7070); }
 let mut pc: u32 = 0x110f7070;
 loop { match pc {
 0x110f7070 => {
  cpu.push(0x110f7075); f_110f7080(cpu);
  pc = 0x110f70b0; continue;
 }
 0x110f70b0 => {
  { let v = 0x110f70c0u32; cpu.push(v); }
  cpu.push(0x110f70ba); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7080(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7080); }
 let mut pc: u32 = 0x110f7080;
 loop { match pc {
 0x110f7080 => {
  { let v = 0x11183804u32; cpu.push(v); }
  { let v = 0x1116fc60u32; cpu.push(v); }
  { let v = 0x1116b004u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11183800u32; cpu.push(v); }
  { let v: u32 = 0x112c6cc0u32; cpu.ecx = v; }
  cpu.push(0x110f70a0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f70c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f70c0); }
 let mut pc: u32 = 0x110f70c0;
 loop { match pc {
 0x110f70c0 => {
  { let v: u32 = 0x112c6cc0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f70d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f70d0); }
 let mut pc: u32 = 0x110f70d0;
 loop { match pc {
 0x110f70d0 => {
  cpu.push(0x110f70d5); f_110f70e0(cpu);
  pc = 0x110f7110; continue;
 }
 0x110f7110 => {
  { let v = 0x110f7120u32; cpu.push(v); }
  cpu.push(0x110f711a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f70e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f70e0); }
 let mut pc: u32 = 0x110f70e0;
 loop { match pc {
 0x110f70e0 => {
  { let v = 0x11183838u32; cpu.push(v); }
  { let v = 0x1116fc60u32; cpu.push(v); }
  { let v = 0x1116b004u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11183834u32; cpu.push(v); }
  { let v: u32 = 0x112c72b0u32; cpu.ecx = v; }
  cpu.push(0x110f7100); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7120(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7120); }
 let mut pc: u32 = 0x110f7120;
 loop { match pc {
 0x110f7120 => {
  { let v: u32 = 0x112c72b0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7130(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7130); }
 let mut pc: u32 = 0x110f7130;
 loop { match pc {
 0x110f7130 => {
  cpu.push(0x110f7135); f_110f7140(cpu);
  pc = 0x110f7170; continue;
 }
 0x110f7170 => {
  { let v = 0x110f7180u32; cpu.push(v); }
  cpu.push(0x110f717a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7140(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7140); }
 let mut pc: u32 = 0x110f7140;
 loop { match pc {
 0x110f7140 => {
  { let v = 0x11183870u32; cpu.push(v); }
  { let v = 0x1116fc60u32; cpu.push(v); }
  { let v = 0x1116b004u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1118386cu32; cpu.push(v); }
  { let v: u32 = 0x112c6d60u32; cpu.ecx = v; }
  cpu.push(0x110f7160); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7180(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7180); }
 let mut pc: u32 = 0x110f7180;
 loop { match pc {
 0x110f7180 => {
  { let v: u32 = 0x112c6d60u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7190(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7190); }
 let mut pc: u32 = 0x110f7190;
 loop { match pc {
 0x110f7190 => {
  cpu.push(0x110f7195); f_110f71a0(cpu);
  pc = 0x110f71d0; continue;
 }
 0x110f71d0 => {
  { let v = 0x110f71e0u32; cpu.push(v); }
  cpu.push(0x110f71da); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f71a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f71a0); }
 let mut pc: u32 = 0x110f71a0;
 loop { match pc {
 0x110f71a0 => {
  { let v = 0x111838acu32; cpu.push(v); }
  { let v = 0x1116fc60u32; cpu.push(v); }
  { let v = 0x1116b004u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x111838a8u32; cpu.push(v); }
  { let v: u32 = 0x112c73d0u32; cpu.ecx = v; }
  cpu.push(0x110f71c0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f71e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f71e0); }
 let mut pc: u32 = 0x110f71e0;
 loop { match pc {
 0x110f71e0 => {
  { let v: u32 = 0x112c73d0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f71f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f71f0); }
 let mut pc: u32 = 0x110f71f0;
 loop { match pc {
 0x110f71f0 => {
  cpu.push(0x110f71f5); f_110f7200(cpu);
  pc = 0x110f7230; continue;
 }
 0x110f7230 => {
  { let v = 0x110f7240u32; cpu.push(v); }
  cpu.push(0x110f723a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7200(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7200); }
 let mut pc: u32 = 0x110f7200;
 loop { match pc {
 0x110f7200 => {
  { let v = 0x111838e4u32; cpu.push(v); }
  { let v = 0x1116fc60u32; cpu.push(v); }
  { let v = 0x1116c084u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x111838e0u32; cpu.push(v); }
  { let v: u32 = 0x112c7080u32; cpu.ecx = v; }
  cpu.push(0x110f7220); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7240(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7240); }
 let mut pc: u32 = 0x110f7240;
 loop { match pc {
 0x110f7240 => {
  { let v: u32 = 0x112c7080u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7250(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7250); }
 let mut pc: u32 = 0x110f7250;
 loop { match pc {
 0x110f7250 => {
  cpu.push(0x110f7255); f_110f7260(cpu);
  pc = 0x110f7290; continue;
 }
 0x110f7290 => {
  { let v = 0x110f72a0u32; cpu.push(v); }
  cpu.push(0x110f729a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7260(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7260); }
 let mut pc: u32 = 0x110f7260;
 loop { match pc {
 0x110f7260 => {
  { let v = 0x11183928u32; cpu.push(v); }
  { let v = 0x1116fc60u32; cpu.push(v); }
  { let v = 0x1116c084u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11183924u32; cpu.push(v); }
  { let v: u32 = 0x112c6d10u32; cpu.ecx = v; }
  cpu.push(0x110f7280); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f72a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f72a0); }
 let mut pc: u32 = 0x110f72a0;
 loop { match pc {
 0x110f72a0 => {
  { let v: u32 = 0x112c6d10u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f72b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f72b0); }
 let mut pc: u32 = 0x110f72b0;
 loop { match pc {
 0x110f72b0 => {
  cpu.push(0x110f72b5); f_110f72c0(cpu);
  pc = 0x110f72f0; continue;
 }
 0x110f72f0 => {
  { let v = 0x110f7300u32; cpu.push(v); }
  cpu.push(0x110f72fa); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f72c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f72c0); }
 let mut pc: u32 = 0x110f72c0;
 loop { match pc {
 0x110f72c0 => {
  { let v = 0x11183994u32; cpu.push(v); }
  { let v = 0x1118396cu32; cpu.push(v); }
  { let v = 0x1116bb98u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11183964u32; cpu.push(v); }
  { let v: u32 = 0x112c6fe0u32; cpu.ecx = v; }
  cpu.push(0x110f72e0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7300(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7300); }
 let mut pc: u32 = 0x110f7300;
 loop { match pc {
 0x110f7300 => {
  { let v: u32 = 0x112c6fe0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7310(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7310); }
 let mut pc: u32 = 0x110f7310;
 loop { match pc {
 0x110f7310 => {
  cpu.push(0x110f7315); f_110f7320(cpu);
  pc = 0x110f7350; continue;
 }
 0x110f7350 => {
  { let v = 0x110f7360u32; cpu.push(v); }
  cpu.push(0x110f735a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7320(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7320); }
 let mut pc: u32 = 0x110f7320;
 loop { match pc {
 0x110f7320 => {
  { let v = 0x111839f0u32; cpu.push(v); }
  { let v = 0x1118396cu32; cpu.push(v); }
  { let v = 0x1116bb98u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x111839e4u32; cpu.push(v); }
  { let v: u32 = 0x112c6f40u32; cpu.ecx = v; }
  cpu.push(0x110f7340); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7360(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7360); }
 let mut pc: u32 = 0x110f7360;
 loop { match pc {
 0x110f7360 => {
  { let v: u32 = 0x112c6f40u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7370(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7370); }
 let mut pc: u32 = 0x110f7370;
 loop { match pc {
 0x110f7370 => {
  cpu.push(0x110f7375); f_110f7380(cpu);
  pc = 0x110f73b0; continue;
 }
 0x110f73b0 => {
  { let v = 0x110f73c0u32; cpu.push(v); }
  cpu.push(0x110f73ba); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7380(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7380); }
 let mut pc: u32 = 0x110f7380;
 loop { match pc {
 0x110f7380 => {
  { let v = 0x11183a50u32; cpu.push(v); }
  { let v = 0x1118396cu32; cpu.push(v); }
  { let v = 0x1116bb98u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11183a44u32; cpu.push(v); }
  { let v: u32 = 0x112c7330u32; cpu.ecx = v; }
  cpu.push(0x110f73a0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f73c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f73c0); }
 let mut pc: u32 = 0x110f73c0;
 loop { match pc {
 0x110f73c0 => {
  { let v: u32 = 0x112c7330u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f73d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f73d0); }
 let mut pc: u32 = 0x110f73d0;
 loop { match pc {
 0x110f73d0 => {
  cpu.push(0x110f73d5); f_110f73e0(cpu);
  pc = 0x110f7410; continue;
 }
 0x110f7410 => {
  { let v = 0x110f7420u32; cpu.push(v); }
  cpu.push(0x110f741a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f73e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f73e0); }
 let mut pc: u32 = 0x110f73e0;
 loop { match pc {
 0x110f73e0 => {
  { let v = 0x11183ab8u32; cpu.push(v); }
  { let v = 0x1118396cu32; cpu.push(v); }
  { let v = 0x1116bb98u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11183aa8u32; cpu.push(v); }
  { let v: u32 = 0x112c6b30u32; cpu.ecx = v; }
  cpu.push(0x110f7400); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7420(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7420); }
 let mut pc: u32 = 0x110f7420;
 loop { match pc {
 0x110f7420 => {
  { let v: u32 = 0x112c6b30u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7430(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7430); }
 let mut pc: u32 = 0x110f7430;
 loop { match pc {
 0x110f7430 => {
  cpu.push(0x110f7435); f_110f7440(cpu);
  pc = 0x110f7470; continue;
 }
 0x110f7470 => {
  { let v = 0x110f7480u32; cpu.push(v); }
  cpu.push(0x110f747a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7440(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7440); }
 let mut pc: u32 = 0x110f7440;
 loop { match pc {
 0x110f7440 => {
  { let v = 0x11183b24u32; cpu.push(v); }
  { let v = 0x1118396cu32; cpu.push(v); }
  { let v = 0x1116bb98u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11183b1cu32; cpu.push(v); }
  { let v: u32 = 0x112c6ef0u32; cpu.ecx = v; }
  cpu.push(0x110f7460); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7480(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7480); }
 let mut pc: u32 = 0x110f7480;
 loop { match pc {
 0x110f7480 => {
  { let v: u32 = 0x112c6ef0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7490(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7490); }
 let mut pc: u32 = 0x110f7490;
 loop { match pc {
 0x110f7490 => {
  cpu.push(0x110f7495); f_110f74a0(cpu);
  pc = 0x110f74d0; continue;
 }
 0x110f74d0 => {
  { let v = 0x110f74e0u32; cpu.push(v); }
  cpu.push(0x110f74da); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f74a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f74a0); }
 let mut pc: u32 = 0x110f74a0;
 loop { match pc {
 0x110f74a0 => {
  { let v = 0x11183b84u32; cpu.push(v); }
  { let v = 0x1118396cu32; cpu.push(v); }
  { let v = 0x1116bb98u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11183b78u32; cpu.push(v); }
  { let v: u32 = 0x112c69f0u32; cpu.ecx = v; }
  cpu.push(0x110f74c0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f74e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f74e0); }
 let mut pc: u32 = 0x110f74e0;
 loop { match pc {
 0x110f74e0 => {
  { let v: u32 = 0x112c69f0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f74f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f74f0); }
 let mut pc: u32 = 0x110f74f0;
 loop { match pc {
 0x110f74f0 => {
  cpu.push(0x110f74f5); f_110f7500(cpu);
  pc = 0x110f7530; continue;
 }
 0x110f7530 => {
  { let v = 0x110f7540u32; cpu.push(v); }
  cpu.push(0x110f753a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7500(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7500); }
 let mut pc: u32 = 0x110f7500;
 loop { match pc {
 0x110f7500 => {
  { let v = 0x11183c20u32; cpu.push(v); }
  { let v = 0x11183bf0u32; cpu.push(v); }
  { let v = 0x1116c950u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11183be4u32; cpu.push(v); }
  { let v: u32 = 0x112c7260u32; cpu.ecx = v; }
  cpu.push(0x110f7520); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7540(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7540); }
 let mut pc: u32 = 0x110f7540;
 loop { match pc {
 0x110f7540 => {
  { let v: u32 = 0x112c7260u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7550(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7550); }
 let mut pc: u32 = 0x110f7550;
 loop { match pc {
 0x110f7550 => {
  cpu.push(0x110f7555); f_110f7560(cpu);
  pc = 0x110f7590; continue;
 }
 0x110f7590 => {
  { let v = 0x110f75a0u32; cpu.push(v); }
  cpu.push(0x110f759a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7560(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7560); }
 let mut pc: u32 = 0x110f7560;
 loop { match pc {
 0x110f7560 => {
  { let v = 0x11183c80u32; cpu.push(v); }
  { let v = 0x11183bf0u32; cpu.push(v); }
  { let v = 0x1116c950u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11183c70u32; cpu.push(v); }
  { let v: u32 = 0x112c7380u32; cpu.ecx = v; }
  cpu.push(0x110f7580); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f75a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f75a0); }
 let mut pc: u32 = 0x110f75a0;
 loop { match pc {
 0x110f75a0 => {
  { let v: u32 = 0x112c7380u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
