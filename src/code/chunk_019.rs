#![allow(warnings)]
use recomp_runtime::Cpu;
use super::*;

pub fn f_11001000(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001000); }
 let mut pc: u32 = 0x11001000;
 loop { match pc {
 0x11001000 => {
  cpu.push(0x11001005); f_11001010(cpu);
  pc = 0x11001030; continue;
 }
 0x11001030 => {
  { let v = 0x11001040u32; cpu.push(v); }
  cpu.push(0x1100103a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001010(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001010); }
 let mut pc: u32 = 0x11001010;
 loop { match pc {
 0x11001010 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1118e8e0u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x1118e8e4u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x1118e8e8u32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001040(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001040); }
 let mut pc: u32 = 0x11001040;
 loop { match pc {
 0x11001040 => {
  { let v: u32 = cpu.r32(0x1118e8e0u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11001052; continue; }
  pc = 0x11001049; continue;
 }
 0x11001049 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1100104f); f_111398cf(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x11001052; continue;
 }
 0x11001052 => {
  { let v: u32 = 0x0u32; cpu.w32(0x1118e8e0u32, v); }
  { let v: u32 = 0x0u32; cpu.w32(0x1118e8e4u32, v); }
  { let v: u32 = 0x0u32; cpu.w32(0x1118e8e8u32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001080(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001080); }
 let mut pc: u32 = 0x11001080;
 loop { match pc {
 0x11001080 => {
  cpu.push(0x11001085); f_11001090(cpu);
  pc = 0x110010b0; continue;
 }
 0x110010b0 => {
  { let v = 0x110010c0u32; cpu.push(v); }
  cpu.push(0x110010ba); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001090(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001090); }
 let mut pc: u32 = 0x11001090;
 loop { match pc {
 0x11001090 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1118e6a0u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x1118e6a4u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x1118e6a8u32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110010c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110010c0); }
 let mut pc: u32 = 0x110010c0;
 loop { match pc {
 0x110010c0 => {
  { let v: u32 = cpu.r32(0x1118e6a0u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110010d2; continue; }
  pc = 0x110010c9; continue;
 }
 0x110010c9 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110010cf); f_111398cf(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x110010d2; continue;
 }
 0x110010d2 => {
  { let v: u32 = 0x0u32; cpu.w32(0x1118e6a0u32, v); }
  { let v: u32 = 0x0u32; cpu.w32(0x1118e6a4u32, v); }
  { let v: u32 = 0x0u32; cpu.w32(0x1118e6a8u32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001100(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001100); }
 let mut pc: u32 = 0x11001100;
 loop { match pc {
 0x11001100 => {
  cpu.push(0x11001105); f_11001110(cpu);
  pc = 0x11001130; continue;
 }
 0x11001130 => {
  { let v = 0x11001140u32; cpu.push(v); }
  cpu.push(0x1100113a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001110(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001110); }
 let mut pc: u32 = 0x11001110;
 loop { match pc {
 0x11001110 => {
  { let v = 0x1116afd0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116afc8u32; cpu.push(v); }
  { let v: u32 = 0x1118d708u32; cpu.ecx = v; }
  cpu.push(0x1100112a); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001140(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001140); }
 let mut pc: u32 = 0x11001140;
 loop { match pc {
 0x11001140 => {
  { let v: u32 = 0x1118d708u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001150(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001150); }
 let mut pc: u32 = 0x11001150;
 loop { match pc {
 0x11001150 => {
  cpu.push(0x11001155); f_11001160(cpu);
  pc = 0x11001180; continue;
 }
 0x11001180 => {
  { let v = 0x11001190u32; cpu.push(v); }
  cpu.push(0x1100118a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001160(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001160); }
 let mut pc: u32 = 0x11001160;
 loop { match pc {
 0x11001160 => {
  { let v = 0x1116aff0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116afe8u32; cpu.push(v); }
  { let v: u32 = 0x1118fbe0u32; cpu.ecx = v; }
  cpu.push(0x1100117a); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001190(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001190); }
 let mut pc: u32 = 0x11001190;
 loop { match pc {
 0x11001190 => {
  { let v: u32 = 0x1118fbe0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110011a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110011a0); }
 let mut pc: u32 = 0x110011a0;
 loop { match pc {
 0x110011a0 => {
  cpu.push(0x110011a5); f_110011b0(cpu);
  pc = 0x110011e0; continue;
 }
 0x110011e0 => {
  { let v = 0x110011f0u32; cpu.push(v); }
  cpu.push(0x110011ea); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110011b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110011b0); }
 let mut pc: u32 = 0x110011b0;
 loop { match pc {
 0x110011b0 => {
  { let v = 0x1116b00cu32; cpu.push(v); }
  { let v = 0x1116b008u32; cpu.push(v); }
  { let v = 0x1116b004u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1116b008u32; cpu.push(v); }
  { let v: u32 = 0x1118f480u32; cpu.ecx = v; }
  cpu.push(0x110011d0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110011f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110011f0); }
 let mut pc: u32 = 0x110011f0;
 loop { match pc {
 0x110011f0 => {
  { let v: u32 = 0x1118f480u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001200(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001200); }
 let mut pc: u32 = 0x11001200;
 loop { match pc {
 0x11001200 => {
  cpu.push(0x11001205); f_11001210(cpu);
  pc = 0x11001240; continue;
 }
 0x11001240 => {
  { let v = 0x11001250u32; cpu.push(v); }
  cpu.push(0x1100124a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001210(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001210); }
 let mut pc: u32 = 0x11001210;
 loop { match pc {
 0x11001210 => {
  { let v = 0x1116b054u32; cpu.push(v); }
  { let v = 0x1116b044u32; cpu.push(v); }
  { let v = 0x1116b004u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116b034u32; cpu.push(v); }
  { let v: u32 = 0x1118d198u32; cpu.ecx = v; }
  cpu.push(0x11001230); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001250(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001250); }
 let mut pc: u32 = 0x11001250;
 loop { match pc {
 0x11001250 => {
  { let v: u32 = 0x1118d198u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001260(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001260); }
 let mut pc: u32 = 0x11001260;
 loop { match pc {
 0x11001260 => {
  cpu.push(0x11001265); f_11001270(cpu);
  pc = 0x11001290; continue;
 }
 0x11001290 => {
  { let v = 0x110012a0u32; cpu.push(v); }
  cpu.push(0x1100129a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001270(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001270); }
 let mut pc: u32 = 0x11001270;
 loop { match pc {
 0x11001270 => {
  { let v = 0x1116b084u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116b07cu32; cpu.push(v); }
  { let v: u32 = 0x1118ef80u32; cpu.ecx = v; }
  cpu.push(0x1100128a); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110012a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110012a0); }
 let mut pc: u32 = 0x110012a0;
 loop { match pc {
 0x110012a0 => {
  { let v: u32 = 0x1118ef80u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110012b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110012b0); }
 let mut pc: u32 = 0x110012b0;
 loop { match pc {
 0x110012b0 => {
  cpu.push(0x110012b5); f_110012c0(cpu);
  pc = 0x110012e0; continue;
 }
 0x110012e0 => {
  { let v = 0x110012f0u32; cpu.push(v); }
  cpu.push(0x110012ea); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110012c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110012c0); }
 let mut pc: u32 = 0x110012c0;
 loop { match pc {
 0x110012c0 => {
  { let v = 0x1116b0d8u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116b0d0u32; cpu.push(v); }
  { let v: u32 = 0x1118e2b0u32; cpu.ecx = v; }
  cpu.push(0x110012da); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110012f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110012f0); }
 let mut pc: u32 = 0x110012f0;
 loop { match pc {
 0x110012f0 => {
  { let v: u32 = 0x1118e2b0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001300(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001300); }
 let mut pc: u32 = 0x11001300;
 loop { match pc {
 0x11001300 => {
  cpu.push(0x11001305); f_11001310(cpu);
  pc = 0x11001330; continue;
 }
 0x11001330 => {
  { let v = 0x11001340u32; cpu.push(v); }
  cpu.push(0x1100133a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001310(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001310); }
 let mut pc: u32 = 0x11001310;
 loop { match pc {
 0x11001310 => {
  { let v = 0x1116b138u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116b130u32; cpu.push(v); }
  { let v: u32 = 0x1118faf0u32; cpu.ecx = v; }
  cpu.push(0x1100132a); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001340(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001340); }
 let mut pc: u32 = 0x11001340;
 loop { match pc {
 0x11001340 => {
  { let v: u32 = 0x1118faf0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001350(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001350); }
 let mut pc: u32 = 0x11001350;
 loop { match pc {
 0x11001350 => {
  cpu.push(0x11001355); f_11001360(cpu);
  pc = 0x11001380; continue;
 }
 0x11001380 => {
  { let v = 0x11001390u32; cpu.push(v); }
  cpu.push(0x1100138a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001360(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001360); }
 let mut pc: u32 = 0x11001360;
 loop { match pc {
 0x11001360 => {
  { let v = 0x1116b16cu32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116b160u32; cpu.push(v); }
  { let v: u32 = 0x1118e9e0u32; cpu.ecx = v; }
  cpu.push(0x1100137a); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001390(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001390); }
 let mut pc: u32 = 0x11001390;
 loop { match pc {
 0x11001390 => {
  { let v: u32 = 0x1118e9e0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110013a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110013a0); }
 let mut pc: u32 = 0x110013a0;
 loop { match pc {
 0x110013a0 => {
  cpu.push(0x110013a5); f_110013b0(cpu);
  pc = 0x110013d0; continue;
 }
 0x110013d0 => {
  { let v = 0x110013e0u32; cpu.push(v); }
  cpu.push(0x110013da); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110013b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110013b0); }
 let mut pc: u32 = 0x110013b0;
 loop { match pc {
 0x110013b0 => {
  { let v = 0x1116b1a8u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116b1a0u32; cpu.push(v); }
  { let v: u32 = 0x1118efd0u32; cpu.ecx = v; }
  cpu.push(0x110013ca); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110013e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110013e0); }
 let mut pc: u32 = 0x110013e0;
 loop { match pc {
 0x110013e0 => {
  { let v: u32 = 0x1118efd0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110013f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110013f0); }
 let mut pc: u32 = 0x110013f0;
 loop { match pc {
 0x110013f0 => {
  cpu.push(0x110013f5); f_11001400(cpu);
  pc = 0x11001420; continue;
 }
 0x11001420 => {
  { let v = 0x11001430u32; cpu.push(v); }
  cpu.push(0x1100142a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001400(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001400); }
 let mut pc: u32 = 0x11001400;
 loop { match pc {
 0x11001400 => {
  { let v = 0x1116b1d8u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116b1d0u32; cpu.push(v); }
  { let v: u32 = 0x1118da28u32; cpu.ecx = v; }
  cpu.push(0x1100141a); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001430(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001430); }
 let mut pc: u32 = 0x11001430;
 loop { match pc {
 0x11001430 => {
  { let v: u32 = 0x1118da28u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001440(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001440); }
 let mut pc: u32 = 0x11001440;
 loop { match pc {
 0x11001440 => {
  cpu.push(0x11001445); f_11001450(cpu);
  pc = 0x11001470; continue;
 }
 0x11001470 => {
  { let v = 0x11001480u32; cpu.push(v); }
  cpu.push(0x1100147a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001450(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001450); }
 let mut pc: u32 = 0x11001450;
 loop { match pc {
 0x11001450 => {
  { let v = 0x1116b228u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116b220u32; cpu.push(v); }
  { let v: u32 = 0x1118e170u32; cpu.ecx = v; }
  cpu.push(0x1100146a); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001480(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001480); }
 let mut pc: u32 = 0x11001480;
 loop { match pc {
 0x11001480 => {
  { let v: u32 = 0x1118e170u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001490(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001490); }
 let mut pc: u32 = 0x11001490;
 loop { match pc {
 0x11001490 => {
  cpu.push(0x11001495); f_110014a0(cpu);
  pc = 0x110014c0; continue;
 }
 0x110014c0 => {
  { let v = 0x110014d0u32; cpu.push(v); }
  cpu.push(0x110014ca); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110014a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110014a0); }
 let mut pc: u32 = 0x110014a0;
 loop { match pc {
 0x110014a0 => {
  { let v = 0x1116b254u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116b248u32; cpu.push(v); }
  { let v: u32 = 0x1118f340u32; cpu.ecx = v; }
  cpu.push(0x110014ba); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110014d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110014d0); }
 let mut pc: u32 = 0x110014d0;
 loop { match pc {
 0x110014d0 => {
  { let v: u32 = 0x1118f340u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110014e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110014e0); }
 let mut pc: u32 = 0x110014e0;
 loop { match pc {
 0x110014e0 => {
  cpu.push(0x110014e5); f_110014f0(cpu);
  pc = 0x11001520; continue;
 }
 0x11001520 => {
  { let v = 0x11001530u32; cpu.push(v); }
  cpu.push(0x1100152a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110014f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110014f0); }
 let mut pc: u32 = 0x110014f0;
 loop { match pc {
 0x110014f0 => {
  { let v = 0x1116b28cu32; cpu.push(v); }
  { let v = 0x1116b280u32; cpu.push(v); }
  { let v = 0x1116b27cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116b280u32; cpu.push(v); }
  { let v: u32 = 0x1118ebc0u32; cpu.ecx = v; }
  cpu.push(0x11001510); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001530(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001530); }
 let mut pc: u32 = 0x11001530;
 loop { match pc {
 0x11001530 => {
  { let v: u32 = 0x1118ebc0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001540(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001540); }
 let mut pc: u32 = 0x11001540;
 loop { match pc {
 0x11001540 => {
  cpu.push(0x11001545); f_11001550(cpu);
  pc = 0x11001570; continue;
 }
 0x11001570 => {
  { let v = 0x11001580u32; cpu.push(v); }
  cpu.push(0x1100157a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001550(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001550); }
 let mut pc: u32 = 0x11001550;
 loop { match pc {
 0x11001550 => {
  { let v = 0x1116b2c0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116b2b8u32; cpu.push(v); }
  { let v: u32 = 0x1118f250u32; cpu.ecx = v; }
  cpu.push(0x1100156a); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001580(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001580); }
 let mut pc: u32 = 0x11001580;
 loop { match pc {
 0x11001580 => {
  { let v: u32 = 0x1118f250u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001590(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001590); }
 let mut pc: u32 = 0x11001590;
 loop { match pc {
 0x11001590 => {
  cpu.push(0x11001595); f_110015a0(cpu);
  pc = 0x110015d0; continue;
 }
 0x110015d0 => {
  { let v = 0x110015e0u32; cpu.push(v); }
  cpu.push(0x110015da); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110015a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110015a0); }
 let mut pc: u32 = 0x110015a0;
 loop { match pc {
 0x110015a0 => {
  { let v = 0x1116b2fcu32; cpu.push(v); }
  { let v = 0x1116b2f0u32; cpu.push(v); }
  { let v = 0x1116b2ecu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116b2e8u32; cpu.push(v); }
  { let v: u32 = 0x1118f960u32; cpu.ecx = v; }
  cpu.push(0x110015c0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110015e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110015e0); }
 let mut pc: u32 = 0x110015e0;
 loop { match pc {
 0x110015e0 => {
  { let v: u32 = 0x1118f960u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110015f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110015f0); }
 let mut pc: u32 = 0x110015f0;
 loop { match pc {
 0x110015f0 => {
  cpu.push(0x110015f5); f_11001600(cpu);
  pc = 0x11001620; continue;
 }
 0x11001620 => {
  { let v = 0x11001630u32; cpu.push(v); }
  cpu.push(0x1100162a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001600(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001600); }
 let mut pc: u32 = 0x11001600;
 loop { match pc {
 0x11001600 => {
  { let v = 0x1116b354u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116b34cu32; cpu.push(v); }
  { let v: u32 = 0x1118ddf0u32; cpu.ecx = v; }
  cpu.push(0x1100161a); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001630(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001630); }
 let mut pc: u32 = 0x11001630;
 loop { match pc {
 0x11001630 => {
  { let v: u32 = 0x1118ddf0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001640(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001640); }
 let mut pc: u32 = 0x11001640;
 loop { match pc {
 0x11001640 => {
  cpu.push(0x11001645); f_11001650(cpu);
  pc = 0x11001680; continue;
 }
 0x11001680 => {
  { let v = 0x11001690u32; cpu.push(v); }
  cpu.push(0x1100168a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001650(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001650); }
 let mut pc: u32 = 0x11001650;
 loop { match pc {
 0x11001650 => {
  { let v = 0x1116b398u32; cpu.push(v); }
  { let v = 0x1116b390u32; cpu.push(v); }
  { let v = 0x1116b27cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116b388u32; cpu.push(v); }
  { let v: u32 = 0x1118e750u32; cpu.ecx = v; }
  cpu.push(0x11001670); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001690(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001690); }
 let mut pc: u32 = 0x11001690;
 loop { match pc {
 0x11001690 => {
  { let v: u32 = 0x1118e750u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110016a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110016a0); }
 let mut pc: u32 = 0x110016a0;
 loop { match pc {
 0x110016a0 => {
  cpu.push(0x110016a5); f_110016b0(cpu);
  pc = 0x110016e0; continue;
 }
 0x110016e0 => {
  { let v = 0x110016f0u32; cpu.push(v); }
  cpu.push(0x110016ea); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110016b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110016b0); }
 let mut pc: u32 = 0x110016b0;
 loop { match pc {
 0x110016b0 => {
  { let v = 0x1116b3d0u32; cpu.push(v); }
  { let v = 0x1116b390u32; cpu.push(v); }
  { let v = 0x1116b27cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116b3c4u32; cpu.push(v); }
  { let v: u32 = 0x1118d0f8u32; cpu.ecx = v; }
  cpu.push(0x110016d0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110016f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110016f0); }
 let mut pc: u32 = 0x110016f0;
 loop { match pc {
 0x110016f0 => {
  { let v: u32 = 0x1118d0f8u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001700(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001700); }
 let mut pc: u32 = 0x11001700;
 loop { match pc {
 0x11001700 => {
  cpu.push(0x11001705); f_11001710(cpu);
  pc = 0x11001730; continue;
 }
 0x11001730 => {
  { let v = 0x11001740u32; cpu.push(v); }
  cpu.push(0x1100173a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001710(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001710); }
 let mut pc: u32 = 0x11001710;
 loop { match pc {
 0x11001710 => {
  { let v = 0x1116b3f8u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116b3ecu32; cpu.push(v); }
  { let v: u32 = 0x1118d0a8u32; cpu.ecx = v; }
  cpu.push(0x1100172a); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001740(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001740); }
 let mut pc: u32 = 0x11001740;
 loop { match pc {
 0x11001740 => {
  { let v: u32 = 0x1118d0a8u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001750(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001750); }
 let mut pc: u32 = 0x11001750;
 loop { match pc {
 0x11001750 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1100176b; continue; }
  pc = 0x11001756; continue;
 }
 0x11001756 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x1100176b; continue; }
  pc = 0x1100175e; continue;
 }
 0x1100175e => {
  { cpu.sub32(cpu.ecx, cpu.r32(0xcu32.wrapping_add(cpu.eax))); }
  if (cpu.sf == cpu.of) { pc = 0x1100176b; continue; }
  pc = 0x11001763; continue;
 }
 0x11001763 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(1))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1100176b => {
  { let v: u8 = cpu.xor8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001770(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001770); }
 let mut pc: u32 = 0x11001770;
 loop { match pc {
 0x11001770 => {
  cpu.push(0x11001775); f_11001780(cpu);
  pc = 0x110017b0; continue;
 }
 0x110017b0 => {
  { let v = 0x110017c0u32; cpu.push(v); }
  cpu.push(0x110017ba); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001780(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001780); }
 let mut pc: u32 = 0x11001780;
 loop { match pc {
 0x11001780 => {
  { let v = 0x1116b43cu32; cpu.push(v); }
  { let v = 0x1116b420u32; cpu.push(v); }
  { let v = 0x1116b41cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116b410u32; cpu.push(v); }
  { let v: u32 = 0x1118e3a0u32; cpu.ecx = v; }
  cpu.push(0x110017a0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110017c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110017c0); }
 let mut pc: u32 = 0x110017c0;
 loop { match pc {
 0x110017c0 => {
  { let v: u32 = 0x1118e3a0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110017d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110017d0); }
 let mut pc: u32 = 0x110017d0;
 loop { match pc {
 0x110017d0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110017da; continue; }
  pc = 0x110017d6; continue;
 }
 0x110017d6 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110017da => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110017e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110017e0); }
 let mut pc: u32 = 0x110017e0;
 loop { match pc {
 0x110017e0 => {
  cpu.push(0x110017e5); f_110017f0(cpu);
  pc = 0x11001820; continue;
 }
 0x11001820 => {
  { let v = 0x11001830u32; cpu.push(v); }
  cpu.push(0x1100182a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110017f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110017f0); }
 let mut pc: u32 = 0x110017f0;
 loop { match pc {
 0x110017f0 => {
  { let v = 0x1116b4d0u32; cpu.push(v); }
  { let v = 0x1116b4a4u32; cpu.push(v); }
  { let v = 0x1116b49cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116b48cu32; cpu.push(v); }
  { let v: u32 = 0x1118e0d0u32; cpu.ecx = v; }
  cpu.push(0x11001810); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001830(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001830); }
 let mut pc: u32 = 0x11001830;
 loop { match pc {
 0x11001830 => {
  { let v: u32 = 0x1118e0d0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001840(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001840); }
 let mut pc: u32 = 0x11001840;
 loop { match pc {
 0x11001840 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x11001875; continue; }
  pc = 0x1100184a; continue;
 }
 0x1100184a => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  if !cpu.sf { pc = 0x1100186f; continue; }
  pc = 0x11001853; continue;
 }
 0x11001853 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1100186f; continue; }
  pc = 0x11001857; continue;
 }
 0x11001857 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11001866; continue; }
  pc = 0x1100185d; continue;
 }
 0x1100185d => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11001863); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x11001866; continue;
 }
 0x11001866 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1100186c); f_111398cf(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x1100186f; continue;
 }
 0x1100186f => {
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x11001875; continue;
 }
 0x11001875 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001880(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001880); }
 let mut pc: u32 = 0x11001880;
 loop { match pc {
 0x11001880 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x11001892); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110018a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110018a0); }
 let mut pc: u32 = 0x110018a0;
 loop { match pc {
 0x110018a0 => {
  cpu.push(0x110018a5); f_110018b0(cpu);
  pc = 0x110018e0; continue;
 }
 0x110018e0 => {
  { let v = 0x110018f0u32; cpu.push(v); }
  cpu.push(0x110018ea); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110018b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110018b0); }
 let mut pc: u32 = 0x110018b0;
 loop { match pc {
 0x110018b0 => {
  { let v = 0x1116b550u32; cpu.push(v); }
  { let v = 0x1116b518u32; cpu.push(v); }
  { let v = 0x1116b50cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116b504u32; cpu.push(v); }
  { let v: u32 = 0x1118ea80u32; cpu.ecx = v; }
  cpu.push(0x110018d0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110018f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110018f0); }
 let mut pc: u32 = 0x110018f0;
 loop { match pc {
 0x110018f0 => {
  { let v: u32 = 0x1118ea80u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001900(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001900); }
 let mut pc: u32 = 0x11001900;
 loop { match pc {
 0x11001900 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  if cpu.zf { pc = 0x1100195e; continue; }
  pc = 0x11001912; continue;
 }
 0x11001912 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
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
  cpu.push(0x1100192f); f_11116d20(cpu);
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
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1100195e => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x11001969); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001980(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001980); }
 let mut pc: u32 = 0x11001980;
 loop { match pc {
 0x11001980 => {
  cpu.push(0x11001985); f_11001990(cpu);
  pc = 0x110019c0; continue;
 }
 0x110019c0 => {
  { let v = 0x110019d0u32; cpu.push(v); }
  cpu.push(0x110019ca); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001990(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001990); }
 let mut pc: u32 = 0x11001990;
 loop { match pc {
 0x11001990 => {
  { let v = 0x1116b5a4u32; cpu.push(v); }
  { let v = 0x1116b594u32; cpu.push(v); }
  { let v = 0x1116b004u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116b594u32; cpu.push(v); }
  { let v: u32 = 0x1118e300u32; cpu.ecx = v; }
  cpu.push(0x110019b0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110019d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110019d0); }
 let mut pc: u32 = 0x110019d0;
 loop { match pc {
 0x110019d0 => {
  { let v: u32 = 0x1118e300u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110019e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110019e0); }
 let mut pc: u32 = 0x110019e0;
 loop { match pc {
 0x110019e0 => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0x4u32.wrapping_add(cpu.ecx))); cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001a00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001a00); }
 let mut pc: u32 = 0x11001a00;
 loop { match pc {
 0x11001a00 => {
  cpu.push(0x11001a05); f_11001a10(cpu);
  pc = 0x11001a40; continue;
 }
 0x11001a40 => {
  { let v = 0x11001a50u32; cpu.push(v); }
  cpu.push(0x11001a4a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001a10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001a10); }
 let mut pc: u32 = 0x11001a10;
 loop { match pc {
 0x11001a10 => {
  { let v = 0x1116b5dcu32; cpu.push(v); }
  { let v = 0x1116b5d0u32; cpu.push(v); }
  { let v = 0x1116b5ccu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116b5c4u32; cpu.push(v); }
  { let v: u32 = 0x1118f6b0u32; cpu.ecx = v; }
  cpu.push(0x11001a30); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001a50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001a50); }
 let mut pc: u32 = 0x11001a50;
 loop { match pc {
 0x11001a50 => {
  { let v: u32 = 0x1118f6b0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001a60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001a60); }
 let mut pc: u32 = 0x11001a60;
 loop { match pc {
 0x11001a60 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11144f18u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x11001a97; continue; }
  pc = 0x11001a92; continue;
 }
 0x11001a92 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  pc = 0x11001a99; continue;
 }
 0x11001a97 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x11001a99; continue;
 }
 0x11001a99 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11001aa8; continue; }
  pc = 0x11001aa1; continue;
 }
 0x11001aa1 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x11001ab1; continue; }
  pc = 0x11001aa5; continue;
 }
 0x11001aa5 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edi = v; }
  pc = 0x11001aa8; continue;
 }
 0x11001aa8 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x11001ab3; continue; }
  pc = 0x11001aac; continue;
 }
 0x11001aac => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  pc = 0x11001ab5; continue;
 }
 0x11001ab1 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x11001ab3; continue;
 }
 0x11001ab3 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x11001ab5; continue;
 }
 0x11001ab5 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11001ac8; continue; }
  pc = 0x11001abd; continue;
 }
 0x11001abd => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x11001ac6; continue; }
  pc = 0x11001ac1; continue;
 }
 0x11001ac1 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  pc = 0x11001ac8; continue;
 }
 0x11001ac6 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x11001ac8; continue;
 }
 0x11001ac8 => {
  { let v: u32 = cpu.sub32(cpu.edi, cpu.ebx); cpu.edi = v; }
  if !cpu.sf { pc = 0x11001ace; continue; }
  pc = 0x11001acc; continue;
 }
 0x11001acc => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x11001ace; continue;
 }
 0x11001ace => {
  { let v: u32 = 0x1u32.wrapping_add(cpu.edi); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x11001adb); f_11116d20(cpu);
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11001b08; continue; }
  pc = 0x11001ae1; continue;
 }
 0x11001ae1 => {
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  pc = 0x11001ae3; continue;
 }
 0x11001ae3 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x11001af7; continue; }
  pc = 0x11001ae7; continue;
 }
 0x11001ae7 => {
  { cpu.and32(cpu.edx, cpu.edx); }
  if (cpu.sf != cpu.of) { pc = 0x11001af7; continue; }
  pc = 0x11001aeb; continue;
 }
 0x11001aeb => {
  { cpu.sub32(cpu.edx, cpu.r32(0xcu32.wrapping_add(cpu.esi))); }
  if (cpu.sf == cpu.of) { pc = 0x11001af7; continue; }
  pc = 0x11001af0; continue;
 }
 0x11001af0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(1))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x11001af9; continue;
 }
 0x11001af7 => {
  { let v: u8 = (cpu.eax as u8) ^ (cpu.eax as u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x11001af9; continue;
 }
 0x11001af9 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { cpu.sub32(cpu.ecx, cpu.edi); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.ebx).wrapping_add(cpu.ecx.wrapping_mul(1)), v); }
  if (cpu.sf != cpu.of) { pc = 0x11001ae3; continue; }
  pc = 0x11001b08; continue;
 }
 0x11001b08 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.edi.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  if cpu.zf { pc = 0x11001b44; continue; }
  pc = 0x11001b23; continue;
 }
 0x11001b23 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  if !cpu.sf { pc = 0x11001b44; continue; }
  pc = 0x11001b2c; continue;
 }
 0x11001b2c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11001b3b; continue; }
  pc = 0x11001b32; continue;
 }
 0x11001b32 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11001b38); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x11001b3b; continue;
 }
 0x11001b3b => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11001b41); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x11001b44; continue;
 }
 0x11001b44 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001b60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001b60); }
 let mut pc: u32 = 0x11001b60;
 loop { match pc {
 0x11001b60 => {
  cpu.push(0x11001b65); f_11001b70(cpu);
  pc = 0x11001ba0; continue;
 }
 0x11001ba0 => {
  { let v = 0x11001bb0u32; cpu.push(v); }
  cpu.push(0x11001baa); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001b70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001b70); }
 let mut pc: u32 = 0x11001b70;
 loop { match pc {
 0x11001b70 => {
  { let v = 0x1116b614u32; cpu.push(v); }
  { let v = 0x1116b610u32; cpu.push(v); }
  { let v = 0x1116b60cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116b604u32; cpu.push(v); }
  { let v: u32 = 0x1118f390u32; cpu.ecx = v; }
  cpu.push(0x11001b90); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001bb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001bb0); }
 let mut pc: u32 = 0x11001bb0;
 loop { match pc {
 0x11001bb0 => {
  { let v: u32 = 0x1118f390u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001bc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001bc0); }
 let mut pc: u32 = 0x11001bc0;
 loop { match pc {
 0x11001bc0 => {
  cpu.push(0x11001bc5); f_11001bd0(cpu);
  pc = 0x11001c00; continue;
 }
 0x11001c00 => {
  { let v = 0x11001c10u32; cpu.push(v); }
  cpu.push(0x11001c0a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001bd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001bd0); }
 let mut pc: u32 = 0x11001bd0;
 loop { match pc {
 0x11001bd0 => {
  { let v = 0x1116b648u32; cpu.push(v); }
  { let v = 0x1116b63cu32; cpu.push(v); }
  { let v = 0x1116b004u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116b634u32; cpu.push(v); }
  { let v: u32 = 0x1118cfb8u32; cpu.ecx = v; }
  cpu.push(0x11001bf0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001c10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001c10); }
 let mut pc: u32 = 0x11001c10;
 loop { match pc {
 0x11001c10 => {
  { let v: u32 = 0x1118cfb8u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001c20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001c20); }
 let mut pc: u32 = 0x11001c20;
 loop { match pc {
 0x11001c20 => {
  cpu.push(0x11001c25); f_11001c30(cpu);
  pc = 0x11001c60; continue;
 }
 0x11001c60 => {
  { let v = 0x11001c70u32; cpu.push(v); }
  cpu.push(0x11001c6a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001c30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001c30); }
 let mut pc: u32 = 0x11001c30;
 loop { match pc {
 0x11001c30 => {
  { let v = 0x1116b698u32; cpu.push(v); }
  { let v = 0x1116b67cu32; cpu.push(v); }
  { let v = 0x1116b678u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116b66cu32; cpu.push(v); }
  { let v: u32 = 0x1118f4d0u32; cpu.ecx = v; }
  cpu.push(0x11001c50); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001c70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001c70); }
 let mut pc: u32 = 0x11001c70;
 loop { match pc {
 0x11001c70 => {
  { let v: u32 = 0x1118f4d0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001c80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001c80); }
 let mut pc: u32 = 0x11001c80;
 loop { match pc {
 0x11001c80 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x11001c92); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.esp)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x1u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = 0x1u32; cpu.w32(0xcu32.wrapping_add(cpu.edx), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001cc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001cc0); }
 let mut pc: u32 = 0x11001cc0;
 loop { match pc {
 0x11001cc0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x20u32); cpu.esp = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0x1116b6d0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x11001ce8); f_11139cae(cpu);
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x11001d08); f_11116d20(cpu);
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.edi = v; }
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
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001d40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001d40); }
 let mut pc: u32 = 0x11001d40;
 loop { match pc {
 0x11001d40 => {
  cpu.push(0x11001d45); f_11001d50(cpu);
  pc = 0x11001d80; continue;
 }
 0x11001d80 => {
  { let v = 0x11001d90u32; cpu.push(v); }
  cpu.push(0x11001d8a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001d50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001d50); }
 let mut pc: u32 = 0x11001d50;
 loop { match pc {
 0x11001d50 => {
  { let v = 0x1116b6f4u32; cpu.push(v); }
  { let v = 0x1116b6e8u32; cpu.push(v); }
  { let v = 0x1116b6e4u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116b6d8u32; cpu.push(v); }
  { let v: u32 = 0x1118ce28u32; cpu.ecx = v; }
  cpu.push(0x11001d70); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001d90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001d90); }
 let mut pc: u32 = 0x11001d90;
 loop { match pc {
 0x11001d90 => {
  { let v: u32 = 0x1118ce28u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001da0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001da0); }
 let mut pc: u32 = 0x11001da0;
 loop { match pc {
 0x11001da0 => {
  cpu.push(0x11001da5); f_11001db0(cpu);
  pc = 0x11001dd0; continue;
 }
 0x11001dd0 => {
  { let v = 0x11001de0u32; cpu.push(v); }
  cpu.push(0x11001dda); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001db0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001db0); }
 let mut pc: u32 = 0x11001db0;
 loop { match pc {
 0x11001db0 => {
  { let v = 0x1116b738u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116b724u32; cpu.push(v); }
  { let v: u32 = 0x1118dd00u32; cpu.ecx = v; }
  cpu.push(0x11001dca); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001de0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001de0); }
 let mut pc: u32 = 0x11001de0;
 loop { match pc {
 0x11001de0 => {
  { let v: u32 = 0x1118dd00u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001df0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001df0); }
 let mut pc: u32 = 0x11001df0;
 loop { match pc {
 0x11001df0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x20u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = 0x1116b780u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x11001e13); f_11139cae(cpu);
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11001e33); f_11116d20(cpu);
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.edi = v; }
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
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001e70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001e70); }
 let mut pc: u32 = 0x11001e70;
 loop { match pc {
 0x11001e70 => {
  cpu.push(0x11001e75); f_11001e80(cpu);
  pc = 0x11001ea0; continue;
 }
 0x11001ea0 => {
  { let v = 0x11001eb0u32; cpu.push(v); }
  cpu.push(0x11001eaa); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001e80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001e80); }
 let mut pc: u32 = 0x11001e80;
 loop { match pc {
 0x11001e80 => {
  { let v = 0x1116b794u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116b784u32; cpu.push(v); }
  { let v: u32 = 0x1118fc30u32; cpu.ecx = v; }
  cpu.push(0x11001e9a); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001eb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001eb0); }
 let mut pc: u32 = 0x11001eb0;
 loop { match pc {
 0x11001eb0 => {
  { let v: u32 = 0x1118fc30u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001ec0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001ec0); }
 let mut pc: u32 = 0x11001ec0;
 loop { match pc {
 0x11001ec0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x20u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = 0x1116b7e8u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x11001ee3); f_11139cae(cpu);
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11001f03); f_11116d20(cpu);
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.edi = v; }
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
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001f40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001f40); }
 let mut pc: u32 = 0x11001f40;
 loop { match pc {
 0x11001f40 => {
  cpu.push(0x11001f45); f_11001f50(cpu);
  pc = 0x11001f80; continue;
 }
 0x11001f80 => {
  { let v = 0x11001f90u32; cpu.push(v); }
  cpu.push(0x11001f8a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001f50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001f50); }
 let mut pc: u32 = 0x11001f50;
 loop { match pc {
 0x11001f50 => {
  { let v = 0x1116b808u32; cpu.push(v); }
  { let v = 0x1116b7f4u32; cpu.push(v); }
  { let v = 0x1116b41cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116b7ecu32; cpu.push(v); }
  { let v: u32 = 0x1118e840u32; cpu.ecx = v; }
  cpu.push(0x11001f70); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001f90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001f90); }
 let mut pc: u32 = 0x11001f90;
 loop { match pc {
 0x11001f90 => {
  { let v: u32 = 0x1118e840u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001fa0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001fa0); }
 let mut pc: u32 = 0x11001fa0;
 loop { match pc {
 0x11001fa0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001fb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001fb0); }
 let mut pc: u32 = 0x11001fb0;
 loop { match pc {
 0x11001fb0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x11002019; continue; }
  pc = 0x11001fbc; continue;
 }
 0x11001fbc => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v = cpu.edi; cpu.push(v); }
  if cpu.zf { pc = 0x11001fca; continue; }
  pc = 0x11001fc5; continue;
 }
 0x11001fc5 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  pc = 0x11001fcc; continue;
 }
 0x11001fca => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x11001fcc; continue;
 }
 0x11001fcc => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(cpu.ecx); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11001fe7); f_11116d20(cpu);
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x11002019; continue;
 }
 0x11002019 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002020(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002020); }
 let mut pc: u32 = 0x11002020;
 loop { match pc {
 0x11002020 => {
  cpu.push(0x11002025); f_11002030(cpu);
  pc = 0x11002060; continue;
 }
 0x11002060 => {
  { let v = 0x11002070u32; cpu.push(v); }
  cpu.push(0x1100206a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002030(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002030); }
 let mut pc: u32 = 0x11002030;
 loop { match pc {
 0x11002030 => {
  { let v = 0x1116b858u32; cpu.push(v); }
  { let v = 0x1116b83cu32; cpu.push(v); }
  { let v = 0x1116b838u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116b82cu32; cpu.push(v); }
  { let v: u32 = 0x1118faa0u32; cpu.ecx = v; }
  cpu.push(0x11002050); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002070(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002070); }
 let mut pc: u32 = 0x11002070;
 loop { match pc {
 0x11002070 => {
  { let v: u32 = 0x1118faa0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002080(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002080); }
 let mut pc: u32 = 0x11002080;
 loop { match pc {
 0x11002080 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11002092; continue; }
  pc = 0x1100208d; continue;
 }
 0x1100208d => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  pc = 0x11002094; continue;
 }
 0x11002092 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x11002094; continue;
 }
 0x11002094 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110020a3; continue; }
  pc = 0x1100209e; continue;
 }
 0x1100209e => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  pc = 0x110020a5; continue;
 }
 0x110020a3 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x110020a5; continue;
 }
 0x110020a5 => {
  { let v: u32 = cpu.ebx.wrapping_add(cpu.eax); cpu.ebx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110020b4); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110020f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110020f0); }
 let mut pc: u32 = 0x110020f0;
 loop { match pc {
 0x110020f0 => {
  cpu.push(0x110020f5); f_11002100(cpu);
  pc = 0x11002130; continue;
 }
 0x11002130 => {
  { let v = 0x11002140u32; cpu.push(v); }
  cpu.push(0x1100213a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002100(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002100); }
 let mut pc: u32 = 0x11002100;
 loop { match pc {
 0x11002100 => {
  { let v = 0x1116b8b0u32; cpu.push(v); }
  { let v = 0x1116b8a4u32; cpu.push(v); }
  { let v = 0x1116b27cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116b89cu32; cpu.push(v); }
  { let v: u32 = 0x1118e440u32; cpu.ecx = v; }
  cpu.push(0x11002120); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002140(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002140); }
 let mut pc: u32 = 0x11002140;
 loop { match pc {
 0x11002140 => {
  { let v: u32 = 0x1118e440u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002150(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002150); }
 let mut pc: u32 = 0x11002150;
 loop { match pc {
 0x11002150 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x11002158); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x11002173; continue; }
  pc = 0x1100215e; continue;
 }
 0x1100215e => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x11002173; continue; }
  pc = 0x11002166; continue;
 }
 0x11002166 => {
  { cpu.sub32(cpu.ecx, cpu.r32(0xcu32.wrapping_add(cpu.esi))); }
  if (cpu.sf == cpu.of) { pc = 0x11002173; continue; }
  pc = 0x1100216b; continue;
 }
 0x1100216b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.ecx); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x11002173 => {
  { let v: u32 = 0x1118fd20u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002180(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002180); }
 let mut pc: u32 = 0x11002180;
 loop { match pc {
 0x11002180 => {
  cpu.push(0x11002185); f_11002190(cpu);
  pc = 0x110021c0; continue;
 }
 0x110021c0 => {
  { let v = 0x110021d0u32; cpu.push(v); }
  cpu.push(0x110021ca); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002190(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002190); }
 let mut pc: u32 = 0x11002190;
 loop { match pc {
 0x11002190 => {
  { let v = 0x1116b8e0u32; cpu.push(v); }
  { let v = 0x1116b4a4u32; cpu.push(v); }
  { let v = 0x1116b49cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116b8d8u32; cpu.push(v); }
  { let v: u32 = 0x1118e1c0u32; cpu.ecx = v; }
  cpu.push(0x110021b0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110021d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110021d0); }
 let mut pc: u32 = 0x110021d0;
 loop { match pc {
 0x110021d0 => {
  { let v: u32 = 0x1118e1c0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110021e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110021e0); }
 let mut pc: u32 = 0x110021e0;
 loop { match pc {
 0x110021e0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  if !cpu.sf { pc = 0x1100222d; continue; }
  pc = 0x110021fd; continue;
 }
 0x110021fd => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x11002223; continue; }
  pc = 0x11002201; continue;
 }
 0x11002201 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11002210; continue; }
  pc = 0x11002207; continue;
 }
 0x11002207 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1100220d); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x11002210; continue;
 }
 0x11002210 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11002216); f_111398cf(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x11002223 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1100222d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002240(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002240); }
 let mut pc: u32 = 0x11002240;
 loop { match pc {
 0x11002240 => {
  cpu.push(0x11002245); f_11002250(cpu);
  pc = 0x11002280; continue;
 }
 0x11002280 => {
  { let v = 0x11002290u32; cpu.push(v); }
  cpu.push(0x1100228a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002250(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002250); }
 let mut pc: u32 = 0x11002250;
 loop { match pc {
 0x11002250 => {
  { let v = 0x1116b90cu32; cpu.push(v); }
  { let v = 0x1116b4a4u32; cpu.push(v); }
  { let v = 0x1116b49cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116b904u32; cpu.push(v); }
  { let v: u32 = 0x1118f0c0u32; cpu.ecx = v; }
  cpu.push(0x11002270); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002290(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002290); }
 let mut pc: u32 = 0x11002290;
 loop { match pc {
 0x11002290 => {
  { let v: u32 = 0x1118f0c0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110022a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110022a0); }
 let mut pc: u32 = 0x110022a0;
 loop { match pc {
 0x110022a0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  if !cpu.zf { pc = 0x110022c9; continue; }
  pc = 0x110022ae; continue;
 }
 0x110022ae => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x110022b6); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110022c9 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11002324; continue; }
  pc = 0x110022cf; continue;
 }
 0x110022cf => {
  { cpu.sub32(cpu.esi, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x11002364; continue; }
  pc = 0x110022d7; continue;
 }
 0x110022d7 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110022de); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x11002324; continue; }
  pc = 0x110022e6; continue;
 }
 0x110022e6 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.esi, cpu.edx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11002324; continue; }
  pc = 0x110022ef; continue;
 }
 0x110022ef => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x1100230b; continue; }
  pc = 0x110022fb; continue;
 }
 0x110022fb => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110022fb; continue; }
  pc = 0x1100230b; continue;
 }
 0x1100230b => {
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
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x11002324 => {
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
  cpu.push(0x1100233e); f_11116d20(cpu);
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
  pc = 0x11002364; continue;
 }
 0x11002364 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002370(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002370); }
 let mut pc: u32 = 0x11002370;
 loop { match pc {
 0x11002370 => {
  cpu.push(0x11002375); f_11002380(cpu);
  pc = 0x110023b0; continue;
 }
 0x110023b0 => {
  { let v = 0x110023c0u32; cpu.push(v); }
  cpu.push(0x110023ba); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002380(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002380); }
 let mut pc: u32 = 0x11002380;
 loop { match pc {
 0x11002380 => {
  { let v = 0x1116b964u32; cpu.push(v); }
  { let v = 0x1116b940u32; cpu.push(v); }
  { let v = 0x1116b93cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116b930u32; cpu.push(v); }
  { let v: u32 = 0x1118de40u32; cpu.ecx = v; }
  cpu.push(0x110023a0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110023c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110023c0); }
 let mut pc: u32 = 0x110023c0;
 loop { match pc {
 0x110023c0 => {
  { let v: u32 = 0x1118de40u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110023d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110023d0); }
 let mut pc: u32 = 0x110023d0;
 loop { match pc {
 0x110023d0 => {
  cpu.push(0x110023d5); f_110023e0(cpu);
  pc = 0x11002410; continue;
 }
 0x11002410 => {
  { let v = 0x11002420u32; cpu.push(v); }
  cpu.push(0x1100241a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110023e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110023e0); }
 let mut pc: u32 = 0x110023e0;
 loop { match pc {
 0x110023e0 => {
  { let v = 0x1116b9acu32; cpu.push(v); }
  { let v = 0x1116b99cu32; cpu.push(v); }
  { let v = 0x1116b27cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116b990u32; cpu.push(v); }
  { let v: u32 = 0x1118edf0u32; cpu.ecx = v; }
  cpu.push(0x11002400); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002420(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002420); }
 let mut pc: u32 = 0x11002420;
 loop { match pc {
 0x11002420 => {
  { let v: u32 = 0x1118edf0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002430(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002430); }
 let mut pc: u32 = 0x11002430;
 loop { match pc {
 0x11002430 => {
  cpu.push(0x11002435); f_11002440(cpu);
  pc = 0x11002470; continue;
 }
 0x11002470 => {
  { let v = 0x11002480u32; cpu.push(v); }
  cpu.push(0x1100247a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002440(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002440); }
 let mut pc: u32 = 0x11002440;
 loop { match pc {
 0x11002440 => {
  { let v = 0x1116b9e8u32; cpu.push(v); }
  { let v = 0x1116b9dcu32; cpu.push(v); }
  { let v = 0x1116b27cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116b9d4u32; cpu.push(v); }
  { let v: u32 = 0x1118e490u32; cpu.ecx = v; }
  cpu.push(0x11002460); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002480(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002480); }
 let mut pc: u32 = 0x11002480;
 loop { match pc {
 0x11002480 => {
  { let v: u32 = 0x1118e490u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002490(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002490); }
 let mut pc: u32 = 0x11002490;
 loop { match pc {
 0x11002490 => {
  cpu.push(0x11002495); f_110024a0(cpu);
  pc = 0x110024d0; continue;
 }
 0x110024d0 => {
  { let v = 0x110024e0u32; cpu.push(v); }
  cpu.push(0x110024da); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110024a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110024a0); }
 let mut pc: u32 = 0x110024a0;
 loop { match pc {
 0x110024a0 => {
  { let v = 0x1116ba10u32; cpu.push(v); }
  { let v = 0x1116b610u32; cpu.push(v); }
  { let v = 0x1116b60cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116ba08u32; cpu.push(v); }
  { let v: u32 = 0x1118d238u32; cpu.ecx = v; }
  cpu.push(0x110024c0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110024e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110024e0); }
 let mut pc: u32 = 0x110024e0;
 loop { match pc {
 0x110024e0 => {
  { let v: u32 = 0x1118d238u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110024f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110024f0); }
 let mut pc: u32 = 0x110024f0;
 loop { match pc {
 0x110024f0 => {
  cpu.push(0x110024f5); f_11002500(cpu);
  pc = 0x11002520; continue;
 }
 0x11002520 => {
  { let v = 0x11002530u32; cpu.push(v); }
  cpu.push(0x1100252a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002500(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002500); }
 let mut pc: u32 = 0x11002500;
 loop { match pc {
 0x11002500 => {
  { let v = 0x1116ba50u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116ba40u32; cpu.push(v); }
  { let v: u32 = 0x1118de90u32; cpu.ecx = v; }
  cpu.push(0x1100251a); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002530(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002530); }
 let mut pc: u32 = 0x11002530;
 loop { match pc {
 0x11002530 => {
  { let v: u32 = 0x1118de90u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002540(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002540); }
 let mut pc: u32 = 0x11002540;
 loop { match pc {
 0x11002540 => {
  cpu.push(0x11002545); f_11002550(cpu);
  pc = 0x11002580; continue;
 }
 0x11002580 => {
  { let v = 0x11002590u32; cpu.push(v); }
  cpu.push(0x1100258a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002550(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002550); }
 let mut pc: u32 = 0x11002550;
 loop { match pc {
 0x11002550 => {
  { let v = 0x1116ba90u32; cpu.push(v); }
  { let v = 0x1116ba84u32; cpu.push(v); }
  { let v = 0x1116ba80u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116ba74u32; cpu.push(v); }
  { let v: u32 = 0x1118df30u32; cpu.ecx = v; }
  cpu.push(0x11002570); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002590(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002590); }
 let mut pc: u32 = 0x11002590;
 loop { match pc {
 0x11002590 => {
  { let v: u32 = 0x1118df30u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110025a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110025a0); }
 let mut pc: u32 = 0x110025a0;
 loop { match pc {
 0x110025a0 => {
  cpu.push(0x110025a5); f_110025b0(cpu);
  pc = 0x110025e0; continue;
 }
 0x110025e0 => {
  { let v = 0x110025f0u32; cpu.push(v); }
  cpu.push(0x110025ea); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110025b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110025b0); }
 let mut pc: u32 = 0x110025b0;
 loop { match pc {
 0x110025b0 => {
  { let v = 0x1116badcu32; cpu.push(v); }
  { let v = 0x1116bad8u32; cpu.push(v); }
  { let v = 0x1116bad4u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116bac8u32; cpu.push(v); }
  { let v: u32 = 0x1118db70u32; cpu.ecx = v; }
  cpu.push(0x110025d0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110025f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110025f0); }
 let mut pc: u32 = 0x110025f0;
 loop { match pc {
 0x110025f0 => {
  { let v: u32 = 0x1118db70u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002600(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002600); }
 let mut pc: u32 = 0x11002600;
 loop { match pc {
 0x11002600 => {
  cpu.push(0x11002605); f_11002610(cpu);
  pc = 0x11002640; continue;
 }
 0x11002640 => {
  { let v = 0x11002650u32; cpu.push(v); }
  cpu.push(0x1100264a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002610(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002610); }
 let mut pc: u32 = 0x11002610;
 loop { match pc {
 0x11002610 => {
  { let v = 0x1116bb4cu32; cpu.push(v); }
  { let v = 0x1116bb1cu32; cpu.push(v); }
  { let v = 0x1116bb14u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116bb08u32; cpu.push(v); }
  { let v: u32 = 0x1118fa50u32; cpu.ecx = v; }
  cpu.push(0x11002630); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002650(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002650); }
 let mut pc: u32 = 0x11002650;
 loop { match pc {
 0x11002650 => {
  { let v: u32 = 0x1118fa50u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002660(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002660); }
 let mut pc: u32 = 0x11002660;
 loop { match pc {
 0x11002660 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11002671; continue; }
  pc = 0x1100266c; continue;
 }
 0x1100266c => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ebp = v; }
  pc = 0x11002673; continue;
 }
 0x11002671 => {
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  pc = 0x11002673; continue;
 }
 0x11002673 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11002682; continue; }
  pc = 0x1100267d; continue;
 }
 0x1100267d => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  pc = 0x11002684; continue;
 }
 0x11002682 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x11002684; continue;
 }
 0x11002684 => {
  { let v: u32 = cpu.ebp.wrapping_add(cpu.eax); cpu.ebp = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11002693); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110026d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110026d0); }
 let mut pc: u32 = 0x110026d0;
 loop { match pc {
 0x110026d0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1100273d; continue; }
  pc = 0x110026dc; continue;
 }
 0x110026dc => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v = cpu.edi; cpu.push(v); }
  if cpu.zf { pc = 0x110026e9; continue; }
  pc = 0x110026e4; continue;
 }
 0x110026e4 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ebp = v; }
  pc = 0x110026eb; continue;
 }
 0x110026e9 => {
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  pc = 0x110026eb; continue;
 }
 0x110026eb => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebp.wrapping_add(cpu.ecx); cpu.ebp = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11002706); f_11116d20(cpu);
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1100273d => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002750(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002750); }
 let mut pc: u32 = 0x11002750;
 loop { match pc {
 0x11002750 => {
  cpu.push(0x11002755); f_11002760(cpu);
  pc = 0x11002790; continue;
 }
 0x11002790 => {
  { let v = 0x110027a0u32; cpu.push(v); }
  cpu.push(0x1100279a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002760(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002760); }
 let mut pc: u32 = 0x11002760;
 loop { match pc {
 0x11002760 => {
  { let v = 0x1116bbd4u32; cpu.push(v); }
  { let v = 0x1116bba0u32; cpu.push(v); }
  { let v = 0x1116bb98u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116bb88u32; cpu.push(v); }
  { let v: u32 = 0x1118ce78u32; cpu.ecx = v; }
  cpu.push(0x11002780); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110027a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110027a0); }
 let mut pc: u32 = 0x110027a0;
 loop { match pc {
 0x110027a0 => {
  { let v: u32 = 0x1118ce78u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110027b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110027b0); }
 let mut pc: u32 = 0x110027b0;
 loop { match pc {
 0x110027b0 => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.esp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x9u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x1100282e; continue; }
  pc = 0x110027c8; continue;
 }
 0x110027c8 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110027d6; continue; }
  pc = 0x110027d1; continue;
 }
 0x110027d1 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ebp = v; }
  pc = 0x110027d8; continue;
 }
 0x110027d6 => {
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  pc = 0x110027d8; continue;
 }
 0x110027d8 => {
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebp.wrapping_add(cpu.ecx); cpu.ebp = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110027f5); f_11116d20(cpu);
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1100282e => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002840(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002840); }
 let mut pc: u32 = 0x11002840;
 loop { match pc {
 0x11002840 => {
  cpu.push(0x11002845); f_11002850(cpu);
  pc = 0x11002870; continue;
 }
 0x11002870 => {
  { let v = 0x11002880u32; cpu.push(v); }
  cpu.push(0x1100287a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002850(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002850); }
 let mut pc: u32 = 0x11002850;
 loop { match pc {
 0x11002850 => {
  { let v = 0x1116bc28u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116bc18u32; cpu.push(v); }
  { let v: u32 = 0x1118d5b8u32; cpu.ecx = v; }
  cpu.push(0x1100286a); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002880(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002880); }
 let mut pc: u32 = 0x11002880;
 loop { match pc {
 0x11002880 => {
  { let v: u32 = 0x1118d5b8u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002890(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002890); }
 let mut pc: u32 = 0x11002890;
 loop { match pc {
 0x11002890 => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.esp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  { let v: u32 = 0x1116bc5cu32; cpu.esi = v; }
  if !cpu.zf { pc = 0x110028a6; continue; }
  pc = 0x110028a1; continue;
 }
 0x110028a1 => {
  { let v: u32 = 0x1116bc54u32; cpu.esi = v; }
  pc = 0x110028a6; continue;
 }
 0x110028a6 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1100290b; continue; }
  pc = 0x110028aa; continue;
 }
 0x110028aa => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v = cpu.edi; cpu.push(v); }
  if cpu.zf { pc = 0x110028b7; continue; }
  pc = 0x110028b2; continue;
 }
 0x110028b2 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ebp = v; }
  pc = 0x110028b9; continue;
 }
 0x110028b7 => {
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  pc = 0x110028b9; continue;
 }
 0x110028b9 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebp.wrapping_add(cpu.ecx); cpu.ebp = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110028d4); f_11116d20(cpu);
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1100290b => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002920(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002920); }
 let mut pc: u32 = 0x11002920;
 loop { match pc {
 0x11002920 => {
  cpu.push(0x11002925); f_11002930(cpu);
  pc = 0x11002960; continue;
 }
 0x11002960 => {
  { let v = 0x11002970u32; cpu.push(v); }
  cpu.push(0x1100296a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002930(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002930); }
 let mut pc: u32 = 0x11002930;
 loop { match pc {
 0x11002930 => {
  { let v = 0x1116bcd0u32; cpu.push(v); }
  { let v = 0x1116bc74u32; cpu.push(v); }
  { let v = 0x1116bc6cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116bc64u32; cpu.push(v); }
  { let v: u32 = 0x1118d4c8u32; cpu.ecx = v; }
  cpu.push(0x11002950); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002970(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002970); }
 let mut pc: u32 = 0x11002970;
 loop { match pc {
 0x11002970 => {
  { let v: u32 = 0x1118d4c8u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002980(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002980); }
 let mut pc: u32 = 0x11002980;
 loop { match pc {
 0x11002980 => {
  cpu.push(0x11002985); f_11002990(cpu);
  pc = 0x110029c0; continue;
 }
 0x110029c0 => {
  { let v = 0x110029d0u32; cpu.push(v); }
  cpu.push(0x110029ca); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002990(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002990); }
 let mut pc: u32 = 0x11002990;
 loop { match pc {
 0x11002990 => {
  { let v = 0x1116bd3cu32; cpu.push(v); }
  { let v = 0x1116bd2cu32; cpu.push(v); }
  { let v = 0x1116b004u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116bd1cu32; cpu.push(v); }
  { let v: u32 = 0x1118d3d0u32; cpu.ecx = v; }
  cpu.push(0x110029b0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110029d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110029d0); }
 let mut pc: u32 = 0x110029d0;
 loop { match pc {
 0x110029d0 => {
  { let v: u32 = 0x1118d3d0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110029e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110029e0); }
 let mut pc: u32 = 0x110029e0;
 loop { match pc {
 0x110029e0 => {
  cpu.push(0x110029e5); f_110029f0(cpu);
  pc = 0x11002a20; continue;
 }
 0x11002a20 => {
  { let v = 0x11002a30u32; cpu.push(v); }
  cpu.push(0x11002a2a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110029f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110029f0); }
 let mut pc: u32 = 0x110029f0;
 loop { match pc {
 0x110029f0 => {
  { let v = 0x1116bd78u32; cpu.push(v); }
  { let v = 0x1116bd6cu32; cpu.push(v); }
  { let v = 0x1116b27cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116bd60u32; cpu.push(v); }
  { let v: u32 = 0x1118d758u32; cpu.ecx = v; }
  cpu.push(0x11002a10); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002a30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002a30); }
 let mut pc: u32 = 0x11002a30;
 loop { match pc {
 0x11002a30 => {
  { let v: u32 = 0x1118d758u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002a40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002a40); }
 let mut pc: u32 = 0x11002a40;
 loop { match pc {
 0x11002a40 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11002a54); f_11116790(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002a60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002a60); }
 let mut pc: u32 = 0x11002a60;
 loop { match pc {
 0x11002a60 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11002a78); f_11116790(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002a80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002a80); }
 let mut pc: u32 = 0x11002a80;
 loop { match pc {
 0x11002a80 => {
  cpu.push(0x11002a85); f_11002a90(cpu);
  pc = 0x11002ac0; continue;
 }
 0x11002ac0 => {
  { let v = 0x11002ad0u32; cpu.push(v); }
  cpu.push(0x11002aca); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002a90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002a90); }
 let mut pc: u32 = 0x11002a90;
 loop { match pc {
 0x11002a90 => {
  { let v = 0x1116bda4u32; cpu.push(v); }
  { let v = 0x1116bd98u32; cpu.push(v); }
  { let v = 0x1116bad4u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116bd98u32; cpu.push(v); }
  { let v: u32 = 0x1118e3f0u32; cpu.ecx = v; }
  cpu.push(0x11002ab0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002ad0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002ad0); }
 let mut pc: u32 = 0x11002ad0;
 loop { match pc {
 0x11002ad0 => {
  { let v: u32 = 0x1118e3f0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002ae0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002ae0); }
 let mut pc: u32 = 0x11002ae0;
 loop { match pc {
 0x11002ae0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11002aef); f_11116800(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002b00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002b00); }
 let mut pc: u32 = 0x11002b00;
 loop { match pc {
 0x11002b00 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11002b13); f_11116800(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002b20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002b20); }
 let mut pc: u32 = 0x11002b20;
 loop { match pc {
 0x11002b20 => {
  cpu.push(0x11002b25); f_11002b30(cpu);
  pc = 0x11002b50; continue;
 }
 0x11002b50 => {
  { let v = 0x11002b60u32; cpu.push(v); }
  cpu.push(0x11002b5a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002b30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002b30); }
 let mut pc: u32 = 0x11002b30;
 loop { match pc {
 0x11002b30 => {
  { let v = 0x1116bdd0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116bdc4u32; cpu.push(v); }
  { let v: u32 = 0x1118e030u32; cpu.ecx = v; }
  cpu.push(0x11002b4a); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002b60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002b60); }
 let mut pc: u32 = 0x11002b60;
 loop { match pc {
 0x11002b60 => {
  { let v: u32 = 0x1118e030u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002b70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002b70); }
 let mut pc: u32 = 0x11002b70;
 loop { match pc {
 0x11002b70 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11002b84); f_11116850(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002b90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002b90); }
 let mut pc: u32 = 0x11002b90;
 loop { match pc {
 0x11002b90 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11002ba8); f_11116850(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002bb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002bb0); }
 let mut pc: u32 = 0x11002bb0;
 loop { match pc {
 0x11002bb0 => {
  cpu.push(0x11002bb5); f_11002bc0(cpu);
  pc = 0x11002be0; continue;
 }
 0x11002be0 => {
  { let v = 0x11002bf0u32; cpu.push(v); }
  cpu.push(0x11002bea); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002bc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002bc0); }
 let mut pc: u32 = 0x11002bc0;
 loop { match pc {
 0x11002bc0 => {
  { let v = 0x1116bdfcu32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116bdf0u32; cpu.push(v); }
  { let v: u32 = 0x1118db20u32; cpu.ecx = v; }
  cpu.push(0x11002bda); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002bf0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002bf0); }
 let mut pc: u32 = 0x11002bf0;
 loop { match pc {
 0x11002bf0 => {
  { let v: u32 = 0x1118db20u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002c00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002c00); }
 let mut pc: u32 = 0x11002c00;
 loop { match pc {
 0x11002c00 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x11002c08); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11002c12); f_11116730(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002c20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002c20); }
 let mut pc: u32 = 0x11002c20;
 loop { match pc {
 0x11002c20 => {
  cpu.push(0x11002c25); f_11002c30(cpu);
  pc = 0x11002c50; continue;
 }
 0x11002c50 => {
  { let v = 0x11002c60u32; cpu.push(v); }
  cpu.push(0x11002c5a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002c30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002c30); }
 let mut pc: u32 = 0x11002c30;
 loop { match pc {
 0x11002c30 => {
  { let v = 0x1116be2cu32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116be20u32; cpu.push(v); }
  { let v: u32 = 0x1118e580u32; cpu.ecx = v; }
  cpu.push(0x11002c4a); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002c60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002c60); }
 let mut pc: u32 = 0x11002c60;
 loop { match pc {
 0x11002c60 => {
  { let v: u32 = 0x1118e580u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002c70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002c70); }
 let mut pc: u32 = 0x11002c70;
 loop { match pc {
 0x11002c70 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x11002c78); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11002c82); f_11116760(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002c90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002c90); }
 let mut pc: u32 = 0x11002c90;
 loop { match pc {
 0x11002c90 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11002c9a); f_111168e0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002ca0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002ca0); }
 let mut pc: u32 = 0x11002ca0;
 loop { match pc {
 0x11002ca0 => {
  cpu.push(0x11002ca5); f_11002cb0(cpu);
  pc = 0x11002cd0; continue;
 }
 0x11002cd0 => {
  { let v = 0x11002ce0u32; cpu.push(v); }
  cpu.push(0x11002cda); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002cb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002cb0); }
 let mut pc: u32 = 0x11002cb0;
 loop { match pc {
 0x11002cb0 => {
  { let v = 0x1116be68u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116be5cu32; cpu.push(v); }
  { let v: u32 = 0x1118cf68u32; cpu.ecx = v; }
  cpu.push(0x11002cca); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002ce0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002ce0); }
 let mut pc: u32 = 0x11002ce0;
 loop { match pc {
 0x11002ce0 => {
  { let v: u32 = 0x1118cf68u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002cf0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002cf0); }
 let mut pc: u32 = 0x11002cf0;
 loop { match pc {
 0x11002cf0 => {
  cpu.push(0x11002cf5); f_11002d00(cpu);
  pc = 0x11002d20; continue;
 }
 0x11002d20 => {
  { let v = 0x11002d30u32; cpu.push(v); }
  cpu.push(0x11002d2a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002d00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002d00); }
 let mut pc: u32 = 0x11002d00;
 loop { match pc {
 0x11002d00 => {
  { let v = 0x1116be9cu32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116be90u32; cpu.push(v); }
  { let v: u32 = 0x1118d988u32; cpu.ecx = v; }
  cpu.push(0x11002d1a); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002d30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002d30); }
 let mut pc: u32 = 0x11002d30;
 loop { match pc {
 0x11002d30 => {
  { let v: u32 = 0x1118d988u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002d40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002d40); }
 let mut pc: u32 = 0x11002d40;
 loop { match pc {
 0x11002d40 => {
  cpu.push(0x11002d45); f_11002d50(cpu);
  pc = 0x11002d80; continue;
 }
 0x11002d80 => {
  { let v = 0x11002d90u32; cpu.push(v); }
  cpu.push(0x11002d8a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002d50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002d50); }
 let mut pc: u32 = 0x11002d50;
 loop { match pc {
 0x11002d50 => {
  { let v = 0x1116bec8u32; cpu.push(v); }
  { let v = 0x1116bebcu32; cpu.push(v); }
  { let v = 0x1116b004u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116bebcu32; cpu.push(v); }
  { let v: u32 = 0x1118dc10u32; cpu.ecx = v; }
  cpu.push(0x11002d70); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002d90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002d90); }
 let mut pc: u32 = 0x11002d90;
 loop { match pc {
 0x11002d90 => {
  { let v: u32 = 0x1118dc10u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002da0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002da0); }
 let mut pc: u32 = 0x11002da0;
 loop { match pc {
 0x11002da0 => {
  cpu.push(0x11002da5); f_11002db0(cpu);
  pc = 0x11002de0; continue;
 }
 0x11002de0 => {
  { let v = 0x11002df0u32; cpu.push(v); }
  cpu.push(0x11002dea); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002db0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002db0); }
 let mut pc: u32 = 0x11002db0;
 loop { match pc {
 0x11002db0 => {
  { let v = 0x1116bef8u32; cpu.push(v); }
  { let v = 0x1116bef0u32; cpu.push(v); }
  { let v = 0x1116bad4u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116bee4u32; cpu.push(v); }
  { let v: u32 = 0x1118e120u32; cpu.ecx = v; }
  cpu.push(0x11002dd0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002df0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002df0); }
 let mut pc: u32 = 0x11002df0;
 loop { match pc {
 0x11002df0 => {
  { let v: u32 = 0x1118e120u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002e00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002e00); }
 let mut pc: u32 = 0x11002e00;
 loop { match pc {
 0x11002e00 => {
  cpu.push(0x11002e05); f_11002e10(cpu);
  pc = 0x11002e30; continue;
 }
 0x11002e30 => {
  { let v = 0x11002e40u32; cpu.push(v); }
  cpu.push(0x11002e3a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002e10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002e10); }
 let mut pc: u32 = 0x11002e10;
 loop { match pc {
 0x11002e10 => {
  { let v = 0x1116bf24u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116bf18u32; cpu.push(v); }
  { let v: u32 = 0x1118cdd8u32; cpu.ecx = v; }
  cpu.push(0x11002e2a); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002e40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002e40); }
 let mut pc: u32 = 0x11002e40;
 loop { match pc {
 0x11002e40 => {
  { let v: u32 = 0x1118cdd8u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002e50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002e50); }
 let mut pc: u32 = 0x11002e50;
 loop { match pc {
 0x11002e50 => {
  cpu.push(0x11002e55); f_11002e60(cpu);
  pc = 0x11002e90; continue;
 }
 0x11002e90 => {
  { let v = 0x11002ea0u32; cpu.push(v); }
  cpu.push(0x11002e9a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002e60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002e60); }
 let mut pc: u32 = 0x11002e60;
 loop { match pc {
 0x11002e60 => {
  { let v = 0x1116bfc4u32; cpu.push(v); }
  { let v = 0x1116bf8cu32; cpu.push(v); }
  { let v = 0x1116bf84u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116bf7cu32; cpu.push(v); }
  { let v: u32 = 0x1118f430u32; cpu.ecx = v; }
  cpu.push(0x11002e80); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002ea0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002ea0); }
 let mut pc: u32 = 0x11002ea0;
 loop { match pc {
 0x11002ea0 => {
  { let v: u32 = 0x1118f430u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002eb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002eb0); }
 let mut pc: u32 = 0x11002eb0;
 loop { match pc {
 0x11002eb0 => {
  cpu.push(0x11002eb5); f_11002ec0(cpu);
  pc = 0x11002ef0; continue;
 }
 0x11002ef0 => {
  { let v = 0x11002f00u32; cpu.push(v); }
  cpu.push(0x11002efa); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002ec0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002ec0); }
 let mut pc: u32 = 0x11002ec0;
 loop { match pc {
 0x11002ec0 => {
  { let v = 0x1116c02cu32; cpu.push(v); }
  { let v = 0x1116c010u32; cpu.push(v); }
  { let v = 0x1116c00cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116c004u32; cpu.push(v); }
  { let v: u32 = 0x1118ec10u32; cpu.ecx = v; }
  cpu.push(0x11002ee0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002f00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002f00); }
 let mut pc: u32 = 0x11002f00;
 loop { match pc {
 0x11002f00 => {
  { let v: u32 = 0x1118ec10u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002f10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002f10); }
 let mut pc: u32 = 0x11002f10;
 loop { match pc {
 0x11002f10 => {
  cpu.push(0x11002f15); f_11002f20(cpu);
  pc = 0x11002f50; continue;
 }
 0x11002f50 => {
  { let v = 0x11002f60u32; cpu.push(v); }
  cpu.push(0x11002f5a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002f20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002f20); }
 let mut pc: u32 = 0x11002f20;
 loop { match pc {
 0x11002f20 => {
  { let v = 0x1116c094u32; cpu.push(v); }
  { let v = 0x1116c088u32; cpu.push(v); }
  { let v = 0x1116c084u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116c07cu32; cpu.push(v); }
  { let v: u32 = 0x1118ee90u32; cpu.ecx = v; }
  cpu.push(0x11002f40); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002f60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002f60); }
 let mut pc: u32 = 0x11002f60;
 loop { match pc {
 0x11002f60 => {
  { let v: u32 = 0x1118ee90u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002f70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002f70); }
 let mut pc: u32 = 0x11002f70;
 loop { match pc {
 0x11002f70 => {
  cpu.push(0x11002f75); f_11002f80(cpu);
  pc = 0x11002fb0; continue;
 }
 0x11002fb0 => {
  { let v = 0x11002fc0u32; cpu.push(v); }
  cpu.push(0x11002fba); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002f80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002f80); }
 let mut pc: u32 = 0x11002f80;
 loop { match pc {
 0x11002f80 => {
  { let v = 0x1116c180u32; cpu.push(v); }
  { let v = 0x1116c0e0u32; cpu.push(v); }
  { let v = 0x1116c0d0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116c0c4u32; cpu.push(v); }
  { let v: u32 = 0x1118fb90u32; cpu.ecx = v; }
  cpu.push(0x11002fa0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002fc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002fc0); }
 let mut pc: u32 = 0x11002fc0;
 loop { match pc {
 0x11002fc0 => {
  { let v: u32 = 0x1118fb90u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002fd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002fd0); }
 let mut pc: u32 = 0x11002fd0;
 loop { match pc {
 0x11002fd0 => {
  cpu.push(0x11002fd5); f_11002fe0(cpu);
  pc = 0x11003010; continue;
 }
 0x11003010 => {
  { let v = 0x11003020u32; cpu.push(v); }
  cpu.push(0x1100301a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002fe0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002fe0); }
 let mut pc: u32 = 0x11002fe0;
 loop { match pc {
 0x11002fe0 => {
  { let v = 0x1116c180u32; cpu.push(v); }
  { let v = 0x1116c1b4u32; cpu.push(v); }
  { let v = 0x1116c1a4u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116c194u32; cpu.push(v); }
  { let v: u32 = 0x1118d478u32; cpu.ecx = v; }
  cpu.push(0x11003000); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003020(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003020); }
 let mut pc: u32 = 0x11003020;
 loop { match pc {
 0x11003020 => {
  { let v: u32 = 0x1118d478u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003030(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003030); }
 let mut pc: u32 = 0x11003030;
 loop { match pc {
 0x11003030 => {
  cpu.push(0x11003035); f_11003040(cpu);
  pc = 0x11003070; continue;
 }
 0x11003070 => {
  { let v = 0x11003080u32; cpu.push(v); }
  cpu.push(0x1100307a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003040(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003040); }
 let mut pc: u32 = 0x11003040;
 loop { match pc {
 0x11003040 => {
  { let v = 0x1116c294u32; cpu.push(v); }
  { let v = 0x1116c270u32; cpu.push(v); }
  { let v = 0x1116c268u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116c258u32; cpu.push(v); }
  { let v: u32 = 0x1118ee40u32; cpu.ecx = v; }
  cpu.push(0x11003060); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003080(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003080); }
 let mut pc: u32 = 0x11003080;
 loop { match pc {
 0x11003080 => {
  { let v: u32 = 0x1118ee40u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003090(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003090); }
 let mut pc: u32 = 0x11003090;
 loop { match pc {
 0x11003090 => {
  cpu.push(0x11003095); f_110030a0(cpu);
  pc = 0x110030d0; continue;
 }
 0x110030d0 => {
  { let v = 0x110030e0u32; cpu.push(v); }
  cpu.push(0x110030da); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110030a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110030a0); }
 let mut pc: u32 = 0x110030a0;
 loop { match pc {
 0x110030a0 => {
  { let v = 0x1116c2ecu32; cpu.push(v); }
  { let v = 0x1116c2c0u32; cpu.push(v); }
  { let v = 0x1116c2bcu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116c2b0u32; cpu.push(v); }
  { let v: u32 = 0x1118df80u32; cpu.ecx = v; }
  cpu.push(0x110030c0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110030e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110030e0); }
 let mut pc: u32 = 0x110030e0;
 loop { match pc {
 0x110030e0 => {
  { let v: u32 = 0x1118df80u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110030f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110030f0); }
 let mut pc: u32 = 0x110030f0;
 loop { match pc {
 0x110030f0 => {
  cpu.push(0x110030f5); f_11003100(cpu);
  pc = 0x11003120; continue;
 }
 0x11003120 => {
  { let v = 0x11003130u32; cpu.push(v); }
  cpu.push(0x1100312a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003100(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003100); }
 let mut pc: u32 = 0x11003100;
 loop { match pc {
 0x11003100 => {
  { let v = 0x1116c318u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116c310u32; cpu.push(v); }
  { let v: u32 = 0x1118f1b0u32; cpu.ecx = v; }
  cpu.push(0x1100311a); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003130(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003130); }
 let mut pc: u32 = 0x11003130;
 loop { match pc {
 0x11003130 => {
  { let v: u32 = 0x1118f1b0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003140(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003140); }
 let mut pc: u32 = 0x11003140;
 loop { match pc {
 0x11003140 => {
  cpu.push(0x11003145); f_11003150(cpu);
  pc = 0x11003170; continue;
 }
 0x11003170 => {
  { let v = 0x11003180u32; cpu.push(v); }
  cpu.push(0x1100317a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003150(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003150); }
 let mut pc: u32 = 0x11003150;
 loop { match pc {
 0x11003150 => {
  { let v = 0x1116c340u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116c338u32; cpu.push(v); }
  { let v: u32 = 0x1118ed50u32; cpu.ecx = v; }
  cpu.push(0x1100316a); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003180(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003180); }
 let mut pc: u32 = 0x11003180;
 loop { match pc {
 0x11003180 => {
  { let v: u32 = 0x1118ed50u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003190(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003190); }
 let mut pc: u32 = 0x11003190;
 loop { match pc {
 0x11003190 => {
  cpu.push(0x11003195); f_110031a0(cpu);
  pc = 0x110031c0; continue;
 }
 0x110031c0 => {
  { let v = 0x110031d0u32; cpu.push(v); }
  cpu.push(0x110031ca); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110031a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110031a0); }
 let mut pc: u32 = 0x110031a0;
 loop { match pc {
 0x110031a0 => {
  { let v = 0x1116c36cu32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116c364u32; cpu.push(v); }
  { let v: u32 = 0x1118e7a0u32; cpu.ecx = v; }
  cpu.push(0x110031ba); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110031d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110031d0); }
 let mut pc: u32 = 0x110031d0;
 loop { match pc {
 0x110031d0 => {
  { let v: u32 = 0x1118e7a0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110031e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110031e0); }
 let mut pc: u32 = 0x110031e0;
 loop { match pc {
 0x110031e0 => {
  cpu.push(0x110031e5); f_110031f0(cpu);
  pc = 0x11003210; continue;
 }
 0x11003210 => {
  { let v = 0x11003220u32; cpu.push(v); }
  cpu.push(0x1100321a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110031f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110031f0); }
 let mut pc: u32 = 0x110031f0;
 loop { match pc {
 0x110031f0 => {
  { let v = 0x1116c394u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116c38cu32; cpu.push(v); }
  { let v: u32 = 0x1118dcb0u32; cpu.ecx = v; }
  cpu.push(0x1100320a); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003220(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003220); }
 let mut pc: u32 = 0x11003220;
 loop { match pc {
 0x11003220 => {
  { let v: u32 = 0x1118dcb0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003230(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003230); }
 let mut pc: u32 = 0x11003230;
 loop { match pc {
 0x11003230 => {
  cpu.push(0x11003235); f_11003240(cpu);
  pc = 0x11003260; continue;
 }
 0x11003260 => {
  { let v = 0x11003270u32; cpu.push(v); }
  cpu.push(0x1100326a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003240(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003240); }
 let mut pc: u32 = 0x11003240;
 loop { match pc {
 0x11003240 => {
  { let v = 0x1116c3c8u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116c3c0u32; cpu.push(v); }
  { let v: u32 = 0x1118e350u32; cpu.ecx = v; }
  cpu.push(0x1100325a); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003270(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003270); }
 let mut pc: u32 = 0x11003270;
 loop { match pc {
 0x11003270 => {
  { let v: u32 = 0x1118e350u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003280(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003280); }
 let mut pc: u32 = 0x11003280;
 loop { match pc {
 0x11003280 => {
  cpu.push(0x11003285); f_11003290(cpu);
  pc = 0x110032b0; continue;
 }
 0x110032b0 => {
  { let v = 0x110032c0u32; cpu.push(v); }
  cpu.push(0x110032ba); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003290(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003290); }
 let mut pc: u32 = 0x11003290;
 loop { match pc {
 0x11003290 => {
  { let v = 0x1116c410u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116c408u32; cpu.push(v); }
  { let v: u32 = 0x1118ea30u32; cpu.ecx = v; }
  cpu.push(0x110032aa); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110032c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110032c0); }
 let mut pc: u32 = 0x110032c0;
 loop { match pc {
 0x110032c0 => {
  { let v: u32 = 0x1118ea30u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110032d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110032d0); }
 let mut pc: u32 = 0x110032d0;
 loop { match pc {
 0x110032d0 => {
  cpu.push(0x110032d5); f_110032e0(cpu);
  pc = 0x11003310; continue;
 }
 0x11003310 => {
  { let v = 0x11003320u32; cpu.push(v); }
  cpu.push(0x1100331a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110032e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110032e0); }
 let mut pc: u32 = 0x110032e0;
 loop { match pc {
 0x110032e0 => {
  { let v = 0x1116c45cu32; cpu.push(v); }
  { let v = 0x1116b388u32; cpu.push(v); }
  { let v = 0x1116b27cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116c44cu32; cpu.push(v); }
  { let v: u32 = 0x1118f660u32; cpu.ecx = v; }
  cpu.push(0x11003300); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003320(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003320); }
 let mut pc: u32 = 0x11003320;
 loop { match pc {
 0x11003320 => {
  { let v: u32 = 0x1118f660u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003330(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003330); }
 let mut pc: u32 = 0x11003330;
 loop { match pc {
 0x11003330 => {
  cpu.push(0x11003335); f_11003340(cpu);
  pc = 0x11003370; continue;
 }
 0x11003370 => {
  { let v = 0x11003380u32; cpu.push(v); }
  cpu.push(0x1100337a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003340(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003340); }
 let mut pc: u32 = 0x11003340;
 loop { match pc {
 0x11003340 => {
  { let v = 0x1116c4c4u32; cpu.push(v); }
  { let v = 0x1116c4b0u32; cpu.push(v); }
  { let v = 0x1116b004u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116c4b0u32; cpu.push(v); }
  { let v: u32 = 0x1118f2f0u32; cpu.ecx = v; }
  cpu.push(0x11003360); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003380(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003380); }
 let mut pc: u32 = 0x11003380;
 loop { match pc {
 0x11003380 => {
  { let v: u32 = 0x1118f2f0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003390(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003390); }
 let mut pc: u32 = 0x11003390;
 loop { match pc {
 0x11003390 => {
  cpu.push(0x11003395); f_110033a0(cpu);
  pc = 0x110033d0; continue;
 }
 0x110033d0 => {
  { let v = 0x110033e0u32; cpu.push(v); }
  cpu.push(0x110033da); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110033a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110033a0); }
 let mut pc: u32 = 0x110033a0;
 loop { match pc {
 0x110033a0 => {
  { let v = 0x1116c5acu32; cpu.push(v); }
  { let v = 0x1116c59cu32; cpu.push(v); }
  { let v = 0x1116c598u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116c588u32; cpu.push(v); }
  { let v: u32 = 0x1118d2d8u32; cpu.ecx = v; }
  cpu.push(0x110033c0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110033e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110033e0); }
 let mut pc: u32 = 0x110033e0;
 loop { match pc {
 0x110033e0 => {
  { let v: u32 = 0x1118d2d8u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110033f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110033f0); }
 let mut pc: u32 = 0x110033f0;
 loop { match pc {
 0x110033f0 => {
  cpu.push(0x110033f5); f_11003400(cpu);
  pc = 0x11003420; continue;
 }
 0x11003420 => {
  { let v = 0x11003430u32; cpu.push(v); }
  cpu.push(0x1100342a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003400(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003400); }
 let mut pc: u32 = 0x11003400;
 loop { match pc {
 0x11003400 => {
  { let v = 0x1116c640u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116c630u32; cpu.push(v); }
  { let v: u32 = 0x1118e5d0u32; cpu.ecx = v; }
  cpu.push(0x1100341a); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003430(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003430); }
 let mut pc: u32 = 0x11003430;
 loop { match pc {
 0x11003430 => {
  { let v: u32 = 0x1118e5d0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003440(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003440); }
 let mut pc: u32 = 0x11003440;
 loop { match pc {
 0x11003440 => {
  cpu.push(0x11003445); f_11003450(cpu);
  pc = 0x11003480; continue;
 }
 0x11003480 => {
  { let v = 0x11003490u32; cpu.push(v); }
  cpu.push(0x1100348a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003450(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003450); }
 let mut pc: u32 = 0x11003450;
 loop { match pc {
 0x11003450 => {
  { let v = 0x1116c67cu32; cpu.push(v); }
  { let v = 0x1116c674u32; cpu.push(v); }
  { let v = 0x1116b27cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116c674u32; cpu.push(v); }
  { let v: u32 = 0x1118d058u32; cpu.ecx = v; }
  cpu.push(0x11003470); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003490(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003490); }
 let mut pc: u32 = 0x11003490;
 loop { match pc {
 0x11003490 => {
  { let v: u32 = 0x1118d058u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110034a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110034a0); }
 let mut pc: u32 = 0x110034a0;
 loop { match pc {
 0x110034a0 => {
  cpu.push(0x110034a5); f_110034b0(cpu);
  pc = 0x110034e0; continue;
 }
 0x110034e0 => {
  { let v = 0x110034f0u32; cpu.push(v); }
  cpu.push(0x110034ea); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110034b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110034b0); }
 let mut pc: u32 = 0x110034b0;
 loop { match pc {
 0x110034b0 => {
  { let v = 0x1116c6b0u32; cpu.push(v); }
  { let v = 0x1116c6a4u32; cpu.push(v); }
  { let v = 0x1116b27cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116c6a4u32; cpu.push(v); }
  { let v: u32 = 0x1118f5c0u32; cpu.ecx = v; }
  cpu.push(0x110034d0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110034f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110034f0); }
 let mut pc: u32 = 0x110034f0;
 loop { match pc {
 0x110034f0 => {
  { let v: u32 = 0x1118f5c0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003500(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003500); }
 let mut pc: u32 = 0x11003500;
 loop { match pc {
 0x11003500 => {
  cpu.push(0x11003505); f_11003510(cpu);
  pc = 0x11003540; continue;
 }
 0x11003540 => {
  { let v = 0x11003550u32; cpu.push(v); }
  cpu.push(0x1100354a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003510(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003510); }
 let mut pc: u32 = 0x11003510;
 loop { match pc {
 0x11003510 => {
  { let v = 0x1116c71cu32; cpu.push(v); }
  { let v = 0x1116c714u32; cpu.push(v); }
  { let v = 0x1116c710u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116c700u32; cpu.push(v); }
  { let v: u32 = 0x1118cf18u32; cpu.ecx = v; }
  cpu.push(0x11003530); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003550(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003550); }
 let mut pc: u32 = 0x11003550;
 loop { match pc {
 0x11003550 => {
  { let v: u32 = 0x1118cf18u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003560(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003560); }
 let mut pc: u32 = 0x11003560;
 loop { match pc {
 0x11003560 => {
  cpu.push(0x11003565); f_11003570(cpu);
  pc = 0x110035a0; continue;
 }
 0x110035a0 => {
  { let v = 0x110035b0u32; cpu.push(v); }
  cpu.push(0x110035aa); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003570(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003570); }
 let mut pc: u32 = 0x11003570;
 loop { match pc {
 0x11003570 => {
  { let v = 0x1116c778u32; cpu.push(v); }
  { let v = 0x1116b610u32; cpu.push(v); }
  { let v = 0x1116b60cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116c768u32; cpu.push(v); }
  { let v: u32 = 0x1118eb20u32; cpu.ecx = v; }
  cpu.push(0x11003590); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110035b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110035b0); }
 let mut pc: u32 = 0x110035b0;
 loop { match pc {
 0x110035b0 => {
  { let v: u32 = 0x1118eb20u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110035c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110035c0); }
 let mut pc: u32 = 0x110035c0;
 loop { match pc {
 0x110035c0 => {
  cpu.push(0x110035c5); f_110035d0(cpu);
  pc = 0x110035f0; continue;
 }
 0x110035f0 => {
  { let v = 0x11003600u32; cpu.push(v); }
  cpu.push(0x110035fa); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110035d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110035d0); }
 let mut pc: u32 = 0x110035d0;
 loop { match pc {
 0x110035d0 => {
  { let v = 0x1116c7c4u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116c7b4u32; cpu.push(v); }
  { let v: u32 = 0x1118d380u32; cpu.ecx = v; }
  cpu.push(0x110035ea); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003600(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003600); }
 let mut pc: u32 = 0x11003600;
 loop { match pc {
 0x11003600 => {
  { let v: u32 = 0x1118d380u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003610(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003610); }
 let mut pc: u32 = 0x11003610;
 loop { match pc {
 0x11003610 => {
  cpu.push(0x11003615); f_11003620(cpu);
  pc = 0x11003650; continue;
 }
 0x11003650 => {
  { let v = 0x11003660u32; cpu.push(v); }
  cpu.push(0x1100365a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003620(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003620); }
 let mut pc: u32 = 0x11003620;
 loop { match pc {
 0x11003620 => {
  { let v = 0x1116c800u32; cpu.push(v); }
  { let v = 0x1116b610u32; cpu.push(v); }
  { let v = 0x1116b60cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116c7f0u32; cpu.push(v); }
  { let v: u32 = 0x1118fc80u32; cpu.ecx = v; }
  cpu.push(0x11003640); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003660(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003660); }
 let mut pc: u32 = 0x11003660;
 loop { match pc {
 0x11003660 => {
  { let v: u32 = 0x1118fc80u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003670(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003670); }
 let mut pc: u32 = 0x11003670;
 loop { match pc {
 0x11003670 => {
  cpu.push(0x11003675); f_11003680(cpu);
  pc = 0x110036b0; continue;
 }
 0x110036b0 => {
  { let v = 0x110036c0u32; cpu.push(v); }
  cpu.push(0x110036ba); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003680(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003680); }
 let mut pc: u32 = 0x11003680;
 loop { match pc {
 0x11003680 => {
  { let v = 0x1116c884u32; cpu.push(v); }
  { let v = 0x1116c844u32; cpu.push(v); }
  { let v = 0x1116c83cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116c830u32; cpu.push(v); }
  { let v: u32 = 0x1118dda0u32; cpu.ecx = v; }
  cpu.push(0x110036a0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110036c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110036c0); }
 let mut pc: u32 = 0x110036c0;
 loop { match pc {
 0x110036c0 => {
  { let v: u32 = 0x1118dda0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110036d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110036d0); }
 let mut pc: u32 = 0x110036d0;
 loop { match pc {
 0x110036d0 => {
  cpu.push(0x110036d5); f_110036e0(cpu);
  pc = 0x11003710; continue;
 }
 0x11003710 => {
  { let v = 0x11003720u32; cpu.push(v); }
  cpu.push(0x1100371a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110036e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110036e0); }
 let mut pc: u32 = 0x110036e0;
 loop { match pc {
 0x110036e0 => {
  { let v = 0x1116c910u32; cpu.push(v); }
  { let v = 0x1116c8ccu32; cpu.push(v); }
  { let v = 0x1116c8c4u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116c8acu32; cpu.push(v); }
  { let v: u32 = 0x1118f700u32; cpu.ecx = v; }
  cpu.push(0x11003700); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003720(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003720); }
 let mut pc: u32 = 0x11003720;
 loop { match pc {
 0x11003720 => {
  { let v: u32 = 0x1118f700u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003730(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003730); }
 let mut pc: u32 = 0x11003730;
 loop { match pc {
 0x11003730 => {
  cpu.push(0x11003735); f_11003740(cpu);
  pc = 0x11003770; continue;
 }
 0x11003770 => {
  { let v = 0x11003780u32; cpu.push(v); }
  cpu.push(0x1100377a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003740(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003740); }
 let mut pc: u32 = 0x11003740;
 loop { match pc {
 0x11003740 => {
  { let v = 0x1116c988u32; cpu.push(v); }
  { let v = 0x1116c958u32; cpu.push(v); }
  { let v = 0x1116c950u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116c948u32; cpu.push(v); }
  { let v: u32 = 0x1118f070u32; cpu.ecx = v; }
  cpu.push(0x11003760); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003780(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003780); }
 let mut pc: u32 = 0x11003780;
 loop { match pc {
 0x11003780 => {
  { let v: u32 = 0x1118f070u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003790(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003790); }
 let mut pc: u32 = 0x11003790;
 loop { match pc {
 0x11003790 => {
  cpu.push(0x11003795); f_110037a0(cpu);
  pc = 0x110037c0; continue;
 }
 0x110037c0 => {
  { let v = 0x110037d0u32; cpu.push(v); }
  cpu.push(0x110037ca); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110037a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110037a0); }
 let mut pc: u32 = 0x110037a0;
 loop { match pc {
 0x110037a0 => {
  { let v = 0x1116c9b4u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116c9a8u32; cpu.push(v); }
  { let v: u32 = 0x1118e8f0u32; cpu.ecx = v; }
  cpu.push(0x110037ba); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110037d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110037d0); }
 let mut pc: u32 = 0x110037d0;
 loop { match pc {
 0x110037d0 => {
  { let v: u32 = 0x1118e8f0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110037e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110037e0); }
 let mut pc: u32 = 0x110037e0;
 loop { match pc {
 0x110037e0 => {
  cpu.push(0x110037e5); f_110037f0(cpu);
  pc = 0x11003820; continue;
 }
 0x11003820 => {
  { let v = 0x11003830u32; cpu.push(v); }
  cpu.push(0x1100382a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110037f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110037f0); }
 let mut pc: u32 = 0x110037f0;
 loop { match pc {
 0x110037f0 => {
  { let v = 0x1116ca38u32; cpu.push(v); }
  { let v = 0x1116ca1cu32; cpu.push(v); }
  { let v = 0x1116ca18u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116ca0cu32; cpu.push(v); }
  { let v: u32 = 0x1118f870u32; cpu.ecx = v; }
  cpu.push(0x11003810); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003830(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003830); }
 let mut pc: u32 = 0x11003830;
 loop { match pc {
 0x11003830 => {
  { let v: u32 = 0x1118f870u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003840(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003840); }
 let mut pc: u32 = 0x11003840;
 loop { match pc {
 0x11003840 => {
  cpu.push(0x11003845); f_11003850(cpu);
  pc = 0x11003870; continue;
 }
 0x11003870 => {
  { let v = 0x11003880u32; cpu.push(v); }
  cpu.push(0x1100387a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003850(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003850); }
 let mut pc: u32 = 0x11003850;
 loop { match pc {
 0x11003850 => {
  { let v = 0x1116ca54u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116ca48u32; cpu.push(v); }
  { let v: u32 = 0x1118ec60u32; cpu.ecx = v; }
  cpu.push(0x1100386a); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003880(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003880); }
 let mut pc: u32 = 0x11003880;
 loop { match pc {
 0x11003880 => {
  { let v: u32 = 0x1118ec60u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003890(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003890); }
 let mut pc: u32 = 0x11003890;
 loop { match pc {
 0x11003890 => {
  cpu.push(0x11003895); f_110038a0(cpu);
  pc = 0x110038d0; continue;
 }
 0x110038d0 => {
  { let v = 0x110038e0u32; cpu.push(v); }
  cpu.push(0x110038da); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110038a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110038a0); }
 let mut pc: u32 = 0x110038a0;
 loop { match pc {
 0x110038a0 => {
  { let v = 0x1116ca88u32; cpu.push(v); }
  { let v = 0x1116ca7cu32; cpu.push(v); }
  { let v = 0x1116c084u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116ca70u32; cpu.push(v); }
  { let v: u32 = 0x1118e210u32; cpu.ecx = v; }
  cpu.push(0x110038c0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110038e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110038e0); }
 let mut pc: u32 = 0x110038e0;
 loop { match pc {
 0x110038e0 => {
  { let v: u32 = 0x1118e210u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110038f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110038f0); }
 let mut pc: u32 = 0x110038f0;
 loop { match pc {
 0x110038f0 => {
  cpu.push(0x110038f5); f_11003900(cpu);
  pc = 0x11003930; continue;
 }
 0x11003930 => {
  { let v = 0x11003940u32; cpu.push(v); }
  cpu.push(0x1100393a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003900(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003900); }
 let mut pc: u32 = 0x11003900;
 loop { match pc {
 0x11003900 => {
  { let v = 0x1116cadcu32; cpu.push(v); }
  { let v = 0x1116ca7cu32; cpu.push(v); }
  { let v = 0x1116c084u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116caccu32; cpu.push(v); }
  { let v: u32 = 0x1118f7a0u32; cpu.ecx = v; }
  cpu.push(0x11003920); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003940(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003940); }
 let mut pc: u32 = 0x11003940;
 loop { match pc {
 0x11003940 => {
  { let v: u32 = 0x1118f7a0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
