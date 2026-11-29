#![allow(warnings)]
use recomp_runtime::Cpu;
use super::*;

pub fn f_004d1118(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1118); }
 let mut pc: u32 = 0x4d1118;
 loop { match pc {
 0x4d1118 => {
  { let v: u32 = cpu.r32(0xffffffbcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1120(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1120); }
 let mut pc: u32 = 0x4d1120;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d1120 => {
  { let v: u32 = 0x4d7fd8u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1130(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1130); }
 let mut pc: u32 = 0x4d1130;
 loop { match pc {
 0x4d1130 => {
  { let v: u32 = 0xcu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1138(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1138); }
 let mut pc: u32 = 0x4d1138;
 loop { match pc {
 0x4d1138 => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1140(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1140); }
 let mut pc: u32 = 0x4d1140;
 loop { match pc {
 0x4d1140 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1148(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1148); }
 let mut pc: u32 = 0x4d1148;
 loop { match pc {
 0x4d1148 => {
  { let v = 0x49a0c0u32; cpu.push(v); }
  { let v = 0x3u32; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0x4u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d115d); f_004c21c2(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d115e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d115e); }
 let mut pc: u32 = 0x4d115e;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d115e => {
  { let v: u32 = 0x4d8070u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1170(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1170); }
 let mut pc: u32 = 0x4d1170;
 loop { match pc {
 0x4d1170 => {
  { let v: u32 = cpu.r32(0xffffffb0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d1179); f_00434280(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d117b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d117b); }
 let mut pc: u32 = 0x4d117b;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d117b => {
  { let v: u32 = 0x4d80b0u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1190(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1190); }
 let mut pc: u32 = 0x4d1190;
 loop { match pc {
 0x4d1190 => {
  { let v: u32 = 0xfffffbecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d119b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d119b); }
 let mut pc: u32 = 0x4d119b;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d119b => {
  { let v: u32 = 0x4d80d8u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d11b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d11b0); }
 let mut pc: u32 = 0x4d11b0;
 loop { match pc {
 0x4d11b0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d11b9); f_00434280(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d11bb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d11bb); }
 let mut pc: u32 = 0x4d11bb;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d11bb => {
  { let v: u32 = 0x4d8100u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d11d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d11d0); }
 let mut pc: u32 = 0x4d11d0;
 loop { match pc {
 0x4d11d0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xd8u32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d11de(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d11de); }
 let mut pc: u32 = 0x4d11de;
 loop { match pc {
 0x4d11de => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xdcu32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d11ec(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d11ec); }
 let mut pc: u32 = 0x4d11ec;
 loop { match pc {
 0x4d11ec => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xe0u32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d11fa(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d11fa); }
 let mut pc: u32 = 0x4d11fa;
 loop { match pc {
 0x4d11fa => {
  { let v = 0x49a0c0u32; cpu.push(v); }
  { let v = 0x3u32; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0xe4u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d1211); f_004c21c2(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1212(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1212); }
 let mut pc: u32 = 0x4d1212;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d1212 => {
  { let v: u32 = 0x4d8128u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1220(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1220); }
 let mut pc: u32 = 0x4d1220;
 loop { match pc {
 0x4d1220 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xd8u32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d122e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d122e); }
 let mut pc: u32 = 0x4d122e;
 loop { match pc {
 0x4d122e => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xdcu32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d123c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d123c); }
 let mut pc: u32 = 0x4d123c;
 loop { match pc {
 0x4d123c => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xe0u32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d124a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d124a); }
 let mut pc: u32 = 0x4d124a;
 loop { match pc {
 0x4d124a => {
  { let v = 0x49a0c0u32; cpu.push(v); }
  { let v = 0x3u32; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0xe4u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d1261); f_004c21c2(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1262(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1262); }
 let mut pc: u32 = 0x4d1262;
 loop { match pc {
 0x4d1262 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x100u32); cpu.ecx = v; }
  f_0049a160(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1270(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1270); }
 let mut pc: u32 = 0x4d1270;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d1270 => {
  { let v: u32 = 0x4d8168u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1280(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1280); }
 let mut pc: u32 = 0x4d1280;
 loop { match pc {
 0x4d1280 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1288(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1288); }
 let mut pc: u32 = 0x4d1288;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d1288 => {
  { let v: u32 = 0x4d81b0u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d12a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d12a0); }
 let mut pc: u32 = 0x4d12a0;
 loop { match pc {
 0x4d12a0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d12a9); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d12ab(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d12ab); }
 let mut pc: u32 = 0x4d12ab;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d12ab => {
  { let v: u32 = 0x4d81d8u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d12c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d12c0); }
 let mut pc: u32 = 0x4d12c0;
 loop { match pc {
 0x4d12c0 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d12c8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d12c8); }
 let mut pc: u32 = 0x4d12c8;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d12c8 => {
  { let v: u32 = 0x4d8200u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d12e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d12e0); }
 let mut pc: u32 = 0x4d12e0;
 loop { match pc {
 0x4d12e0 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d12e8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d12e8); }
 let mut pc: u32 = 0x4d12e8;
 loop { match pc {
 0x4d12e8 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d12f1); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d12f3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d12f3); }
 let mut pc: u32 = 0x4d12f3;
 loop { match pc {
 0x4d12f3 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d12fb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d12fb); }
 let mut pc: u32 = 0x4d12fb;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d12fb => {
  { let v: u32 = 0x4d8228u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1310(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1310); }
 let mut pc: u32 = 0x4d1310;
 loop { match pc {
 0x4d1310 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1318(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1318); }
 let mut pc: u32 = 0x4d1318;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d1318 => {
  { let v: u32 = 0x4d8260u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1330(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1330); }
 let mut pc: u32 = 0x4d1330;
 loop { match pc {
 0x4d1330 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1338(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1338); }
 let mut pc: u32 = 0x4d1338;
 loop { match pc {
 0x4d1338 => {
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1340(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1340); }
 let mut pc: u32 = 0x4d1340;
 loop { match pc {
 0x4d1340 => {
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d1349); f_00434280(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d134b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d134b); }
 let mut pc: u32 = 0x4d134b;
 loop { match pc {
 0x4d134b => {
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d1354); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1356(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1356); }
 let mut pc: u32 = 0x4d1356;
 loop { match pc {
 0x4d1356 => {
  { let v: u32 = 0xffffffb4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_00407ab0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d135e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d135e); }
 let mut pc: u32 = 0x4d135e;
 loop { match pc {
 0x4d135e => {
  { let v: u32 = 0xffffffb4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_00424820(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1366(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1366); }
 let mut pc: u32 = 0x4d1366;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d1366 => {
  { let v: u32 = 0x4d8288u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1370(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1370); }
 let mut pc: u32 = 0x4d1370;
 loop { match pc {
 0x4d1370 => {
  { let v: u32 = 0xfffffeccu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_00419d00(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d137b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d137b); }
 let mut pc: u32 = 0x4d137b;
 loop { match pc {
 0x4d137b => {
  { let v: u32 = 0xfffffec0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_00407b30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1386(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1386); }
 let mut pc: u32 = 0x4d1386;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d1386 => {
  { let v: u32 = 0x4d8310u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1390(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1390); }
 let mut pc: u32 = 0x4d1390;
 loop { match pc {
 0x4d1390 => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1398(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1398); }
 let mut pc: u32 = 0x4d1398;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d1398 => {
  { let v: u32 = 0x4d8340u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d13b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d13b0); }
 let mut pc: u32 = 0x4d13b0;
 loop { match pc {
 0x4d13b0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d13b9); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d13bb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d13bb); }
 let mut pc: u32 = 0x4d13bb;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d13bb => {
  { let v: u32 = 0x4d8368u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d13d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d13d0); }
 let mut pc: u32 = 0x4d13d0;
 loop { match pc {
 0x4d13d0 => {
  { let v: u32 = cpu.r32(0xffffffc0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_00437a70(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d13d8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d13d8); }
 let mut pc: u32 = 0x4d13d8;
 loop { match pc {
 0x4d13d8 => {
  { let v: u32 = cpu.r32(0xffffffc0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0041add0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d13e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d13e0); }
 let mut pc: u32 = 0x4d13e0;
 loop { match pc {
 0x4d13e0 => {
  { let v: u32 = cpu.r32(0xffffffc0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x1cu32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d13eb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d13eb); }
 let mut pc: u32 = 0x4d13eb;
 loop { match pc {
 0x4d13eb => {
  { let v: u32 = cpu.r32(0xffffffc0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x20u32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d13f6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d13f6); }
 let mut pc: u32 = 0x4d13f6;
 loop { match pc {
 0x4d13f6 => {
  { let v: u32 = cpu.r32(0xffffffc0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x24u32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1401(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1401); }
 let mut pc: u32 = 0x4d1401;
 loop { match pc {
 0x4d1401 => {
  { let v: u32 = cpu.r32(0xffffffc4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d140a); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d140c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d140c); }
 let mut pc: u32 = 0x4d140c;
 loop { match pc {
 0x4d140c => {
  { let v: u32 = cpu.r32(0xffffffc4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049d760(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1414(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1414); }
 let mut pc: u32 = 0x4d1414;
 loop { match pc {
 0x4d1414 => {
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d141d); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d141f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d141f); }
 let mut pc: u32 = 0x4d141f;
 loop { match pc {
 0x4d141f => {
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d1428); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d142a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d142a); }
 let mut pc: u32 = 0x4d142a;
 loop { match pc {
 0x4d142a => {
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d1433); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1435(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1435); }
 let mut pc: u32 = 0x4d1435;
 loop { match pc {
 0x4d1435 => {
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d143e); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1440(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1440); }
 let mut pc: u32 = 0x4d1440;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d1440 => {
  { let v: u32 = 0x4d8390u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1450(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1450); }
 let mut pc: u32 = 0x4d1450;
 loop { match pc {
 0x4d1450 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0041add0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1458(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1458); }
 let mut pc: u32 = 0x4d1458;
 loop { match pc {
 0x4d1458 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x1cu32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1463(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1463); }
 let mut pc: u32 = 0x4d1463;
 loop { match pc {
 0x4d1463 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x20u32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d146e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d146e); }
 let mut pc: u32 = 0x4d146e;
 loop { match pc {
 0x4d146e => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x24u32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1479(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1479); }
 let mut pc: u32 = 0x4d1479;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d1479 => {
  { let v: u32 = 0x4d8408u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1490(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1490); }
 let mut pc: u32 = 0x4d1490;
 loop { match pc {
 0x4d1490 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1498(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1498); }
 let mut pc: u32 = 0x4d1498;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d1498 => {
  { let v: u32 = 0x4d8448u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d14b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d14b0); }
 let mut pc: u32 = 0x4d14b0;
 loop { match pc {
 0x4d14b0 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d14b8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d14b8); }
 let mut pc: u32 = 0x4d14b8;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d14b8 => {
  { let v: u32 = 0x4d8470u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d14d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d14d0); }
 let mut pc: u32 = 0x4d14d0;
 loop { match pc {
 0x4d14d0 => {
  { let v: u32 = 0xfffffeccu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d14db(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d14db); }
 let mut pc: u32 = 0x4d14db;
 loop { match pc {
 0x4d14db => {
  { let v: u32 = 0xfffffec0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d14e6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d14e6); }
 let mut pc: u32 = 0x4d14e6;
 loop { match pc {
 0x4d14e6 => {
  { let v: u32 = cpu.r32(0xfffffed4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d14f2); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d14f4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d14f4); }
 let mut pc: u32 = 0x4d14f4;
 loop { match pc {
 0x4d14f4 => {
  { let v: u32 = cpu.r32(0xfffffee4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d14ff(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d14ff); }
 let mut pc: u32 = 0x4d14ff;
 loop { match pc {
 0x4d14ff => {
  { let v: u32 = cpu.r32(0xfffffed8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d150a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d150a); }
 let mut pc: u32 = 0x4d150a;
 loop { match pc {
 0x4d150a => {
  { let v: u32 = 0xfffffec4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1515(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1515); }
 let mut pc: u32 = 0x4d1515;
 loop { match pc {
 0x4d1515 => {
  { let v: u32 = 0xfffffec8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1520(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1520); }
 let mut pc: u32 = 0x4d1520;
 loop { match pc {
 0x4d1520 => {
  { let v: u32 = 0xfffffed4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d152b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d152b); }
 let mut pc: u32 = 0x4d152b;
 loop { match pc {
 0x4d152b => {
  { let v: u32 = cpu.r32(0xfffffec4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d1537); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1539(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1539); }
 let mut pc: u32 = 0x4d1539;
 loop { match pc {
 0x4d1539 => {
  { let v: u32 = cpu.r32(0xfffffef0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1544(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1544); }
 let mut pc: u32 = 0x4d1544;
 loop { match pc {
 0x4d1544 => {
  { let v: u32 = cpu.r32(0xfffffeecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d154f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d154f); }
 let mut pc: u32 = 0x4d154f;
 loop { match pc {
 0x4d154f => {
  { let v: u32 = 0xfffffec8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d155a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d155a); }
 let mut pc: u32 = 0x4d155a;
 loop { match pc {
 0x4d155a => {
  { let v: u32 = 0xfffffec4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1565(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1565); }
 let mut pc: u32 = 0x4d1565;
 loop { match pc {
 0x4d1565 => {
  { let v: u32 = 0xfffffed4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1570(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1570); }
 let mut pc: u32 = 0x4d1570;
 loop { match pc {
 0x4d1570 => {
  { let v: u32 = cpu.r32(0xfffffec4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d157c); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d157e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d157e); }
 let mut pc: u32 = 0x4d157e;
 loop { match pc {
 0x4d157e => {
  { let v: u32 = cpu.r32(0xfffffee8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1589(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1589); }
 let mut pc: u32 = 0x4d1589;
 loop { match pc {
 0x4d1589 => {
  { let v: u32 = cpu.r32(0xfffffeecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1594(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1594); }
 let mut pc: u32 = 0x4d1594;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d1594 => {
  { let v: u32 = 0x4d8498u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d15a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d15a0); }
 let mut pc: u32 = 0x4d15a0;
 loop { match pc {
 0x4d15a0 => {
  { let v: u32 = 0xcu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d15a8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d15a8); }
 let mut pc: u32 = 0x4d15a8;
 loop { match pc {
 0x4d15a8 => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d15b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d15b0); }
 let mut pc: u32 = 0x4d15b0;
 loop { match pc {
 0x4d15b0 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d15b8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d15b8); }
 let mut pc: u32 = 0x4d15b8;
 loop { match pc {
 0x4d15b8 => {
  { let v = 0x49a0c0u32; cpu.push(v); }
  { let v = 0x3u32; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0x4u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d15cd); f_004c21c2(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d15ce(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d15ce); }
 let mut pc: u32 = 0x4d15ce;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d15ce => {
  { let v: u32 = 0x4d8540u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d15e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d15e0); }
 let mut pc: u32 = 0x4d15e0;
 loop { match pc {
 0x4d15e0 => {
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d15e8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d15e8); }
 let mut pc: u32 = 0x4d15e8;
 loop { match pc {
 0x4d15e8 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d15f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d15f0); }
 let mut pc: u32 = 0x4d15f0;
 loop { match pc {
 0x4d15f0 => {
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d15f8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d15f8); }
 let mut pc: u32 = 0x4d15f8;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d15f8 => {
  { let v: u32 = 0x4d8580u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1610(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1610); }
 let mut pc: u32 = 0x4d1610;
 loop { match pc {
 0x4d1610 => {
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1618(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1618); }
 let mut pc: u32 = 0x4d1618;
 loop { match pc {
 0x4d1618 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1620(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1620); }
 let mut pc: u32 = 0x4d1620;
 loop { match pc {
 0x4d1620 => {
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1628(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1628); }
 let mut pc: u32 = 0x4d1628;
 loop { match pc {
 0x4d1628 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1630(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1630); }
 let mut pc: u32 = 0x4d1630;
 loop { match pc {
 0x4d1630 => {
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1638(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1638); }
 let mut pc: u32 = 0x4d1638;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d1638 => {
  { let v: u32 = 0x4d85b8u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1650(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1650); }
 let mut pc: u32 = 0x4d1650;
 loop { match pc {
 0x4d1650 => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1658(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1658); }
 let mut pc: u32 = 0x4d1658;
 loop { match pc {
 0x4d1658 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x1u32; cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4d166e; continue; }
  pc = 0x4d1666; continue;
 }
 0x4d1666 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 0x4d166e => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d166f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d166f); }
 let mut pc: u32 = 0x4d166f;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d166f => {
  { let v: u32 = 0x4d8600u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1680(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1680); }
 let mut pc: u32 = 0x4d1680;
 loop { match pc {
 0x4d1680 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d1689); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d168b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d168b); }
 let mut pc: u32 = 0x4d168b;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d168b => {
  { let v: u32 = 0x4d8630u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d16a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d16a0); }
 let mut pc: u32 = 0x4d16a0;
 loop { match pc {
 0x4d16a0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_004145a0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d16a8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d16a8); }
 let mut pc: u32 = 0x4d16a8;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d16a8 => {
  { let v: u32 = 0x4d8658u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d16c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d16c0); }
 let mut pc: u32 = 0x4d16c0;
 loop { match pc {
 0x4d16c0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049f8c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d16c8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d16c8); }
 let mut pc: u32 = 0x4d16c8;
 loop { match pc {
 0x4d16c8 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x168u32); cpu.ecx = v; }
  f_0049a160(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d16d6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d16d6); }
 let mut pc: u32 = 0x4d16d6;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d16d6 => {
  { let v: u32 = 0x4d8680u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d16e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d16e0); }
 let mut pc: u32 = 0x4d16e0;
 loop { match pc {
 0x4d16e0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049f8c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d16e8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d16e8); }
 let mut pc: u32 = 0x4d16e8;
 loop { match pc {
 0x4d16e8 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x168u32); cpu.ecx = v; }
  f_0049a160(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d16f6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d16f6); }
 let mut pc: u32 = 0x4d16f6;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d16f6 => {
  { let v: u32 = 0x4d86b0u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1700(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1700); }
 let mut pc: u32 = 0x4d1700;
 loop { match pc {
 0x4d1700 => {
  { let v: u32 = 0xfffffeecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d170b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d170b); }
 let mut pc: u32 = 0x4d170b;
 loop { match pc {
 0x4d170b => {
  { let v: u32 = 0xfffffee8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1716(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1716); }
 let mut pc: u32 = 0x4d1716;
 loop { match pc {
 0x4d1716 => {
  { let v: u32 = 0xfffffef0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1721(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1721); }
 let mut pc: u32 = 0x4d1721;
 loop { match pc {
 0x4d1721 => {
  { let v: u32 = 0xfffffee4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d172c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d172c); }
 let mut pc: u32 = 0x4d172c;
 loop { match pc {
 0x4d172c => {
  { let v: u32 = 0xfffffedcu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1737(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1737); }
 let mut pc: u32 = 0x4d1737;
 loop { match pc {
 0x4d1737 => {
  { let v: u32 = 0xfffffee0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1742(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1742); }
 let mut pc: u32 = 0x4d1742;
 loop { match pc {
 0x4d1742 => {
  { let v: u32 = 0xffffff08u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d174d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d174d); }
 let mut pc: u32 = 0x4d174d;
 loop { match pc {
 0x4d174d => {
  { let v: u32 = 0xffffff00u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1758(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1758); }
 let mut pc: u32 = 0x4d1758;
 loop { match pc {
 0x4d1758 => {
  { let v: u32 = 0xffffff14u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1763(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1763); }
 let mut pc: u32 = 0x4d1763;
 loop { match pc {
 0x4d1763 => {
  { let v: u32 = 0xffffff10u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d176e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d176e); }
 let mut pc: u32 = 0x4d176e;
 loop { match pc {
 0x4d176e => {
  { let v: u32 = cpu.r32(0xfffffee4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d177a); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d177c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d177c); }
 let mut pc: u32 = 0x4d177c;
 loop { match pc {
 0x4d177c => {
  { let v: u32 = cpu.r32(0xffffff28u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1787(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1787); }
 let mut pc: u32 = 0x4d1787;
 loop { match pc {
 0x4d1787 => {
  { let v: u32 = cpu.r32(0xffffff1cu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1792(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1792); }
 let mut pc: u32 = 0x4d1792;
 loop { match pc {
 0x4d1792 => {
  { let v: u32 = cpu.r32(0xffffff20u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d179d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d179d); }
 let mut pc: u32 = 0x4d179d;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d179d => {
  { let v: u32 = 0x4d86e0u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d17b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d17b0); }
 let mut pc: u32 = 0x4d17b0;
 loop { match pc {
 0x4d17b0 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d17b8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d17b8); }
 let mut pc: u32 = 0x4d17b8;
 loop { match pc {
 0x4d17b8 => {
  { let v: u32 = 0xcu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d17c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d17c0); }
 let mut pc: u32 = 0x4d17c0;
 loop { match pc {
 0x4d17c0 => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d17c8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d17c8); }
 let mut pc: u32 = 0x4d17c8;
 loop { match pc {
 0x4d17c8 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d17d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d17d0); }
 let mut pc: u32 = 0x4d17d0;
 loop { match pc {
 0x4d17d0 => {
  { let v = 0x49a0c0u32; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0x4u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d17e5); f_004c21c2(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d17e6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d17e6); }
 let mut pc: u32 = 0x4d17e6;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d17e6 => {
  { let v: u32 = 0x4d8770u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d17f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d17f0); }
 let mut pc: u32 = 0x4d17f0;
 loop { match pc {
 0x4d17f0 => {
  { let v: u32 = 0xffffffb4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d17f8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d17f8); }
 let mut pc: u32 = 0x4d17f8;
 loop { match pc {
 0x4d17f8 => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1800(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1800); }
 let mut pc: u32 = 0x4d1800;
 loop { match pc {
 0x4d1800 => {
  { let v: u32 = 0xffffffb8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1808(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1808); }
 let mut pc: u32 = 0x4d1808;
 loop { match pc {
 0x4d1808 => {
  { let v: u32 = 0xffffffbcu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1810(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1810); }
 let mut pc: u32 = 0x4d1810;
 loop { match pc {
 0x4d1810 => {
  { let v: u32 = 0xffffffc0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1818(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1818); }
 let mut pc: u32 = 0x4d1818;
 loop { match pc {
 0x4d1818 => {
  { let v: u32 = 0xffffffc4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1820(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1820); }
 let mut pc: u32 = 0x4d1820;
 loop { match pc {
 0x4d1820 => {
  { let v: u32 = cpu.r32(0xffffffd0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x1u32; cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4d1836; continue; }
  pc = 0x4d182e; continue;
 }
 0x4d182e => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 0x4d1836 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1837(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1837); }
 let mut pc: u32 = 0x4d1837;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d1837 => {
  { let v: u32 = 0x4d87b8u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1850(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1850); }
 let mut pc: u32 = 0x4d1850;
 loop { match pc {
 0x4d1850 => {
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1858(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1858); }
 let mut pc: u32 = 0x4d1858;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d1858 => {
  { let v: u32 = 0x4d8810u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1870(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1870); }
 let mut pc: u32 = 0x4d1870;
 loop { match pc {
 0x4d1870 => {
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1878(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1878); }
 let mut pc: u32 = 0x4d1878;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d1878 => {
  { let v: u32 = 0x4d8838u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1890(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1890); }
 let mut pc: u32 = 0x4d1890;
 loop { match pc {
 0x4d1890 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d1899); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d189b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d189b); }
 let mut pc: u32 = 0x4d189b;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d189b => {
  { let v: u32 = 0x4d8860u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d18b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d18b0); }
 let mut pc: u32 = 0x4d18b0;
 loop { match pc {
 0x4d18b0 => {
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d18b8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d18b8); }
 let mut pc: u32 = 0x4d18b8;
 loop { match pc {
 0x4d18b8 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d18c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d18c0); }
 let mut pc: u32 = 0x4d18c0;
 loop { match pc {
 0x4d18c0 => {
  { let v: u32 = 0xcu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d18c8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d18c8); }
 let mut pc: u32 = 0x4d18c8;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d18c8 => {
  { let v: u32 = 0x4d8888u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d18e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d18e0); }
 let mut pc: u32 = 0x4d18e0;
 loop { match pc {
 0x4d18e0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d18e9); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d18eb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d18eb); }
 let mut pc: u32 = 0x4d18eb;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d18eb => {
  { let v: u32 = 0x4d88c0u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1900(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1900); }
 let mut pc: u32 = 0x4d1900;
 loop { match pc {
 0x4d1900 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_00412d50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1908(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1908); }
 let mut pc: u32 = 0x4d1908;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d1908 => {
  { let v: u32 = 0x4d88e8u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1920(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1920); }
 let mut pc: u32 = 0x4d1920;
 loop { match pc {
 0x4d1920 => {
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1928(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1928); }
 let mut pc: u32 = 0x4d1928;
 loop { match pc {
 0x4d1928 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d1931); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1933(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1933); }
 let mut pc: u32 = 0x4d1933;
 loop { match pc {
 0x4d1933 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d193c); f_00434280(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d193e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d193e); }
 let mut pc: u32 = 0x4d193e;
 loop { match pc {
 0x4d193e => {
  { let v: u32 = 0xcu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1946(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1946); }
 let mut pc: u32 = 0x4d1946;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d1946 => {
  { let v: u32 = 0x4d8910u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1950(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1950); }
 let mut pc: u32 = 0x4d1950;
 loop { match pc {
 0x4d1950 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d1959); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d195b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d195b); }
 let mut pc: u32 = 0x4d195b;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d195b => {
  { let v: u32 = 0x4d8950u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1970(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1970); }
 let mut pc: u32 = 0x4d1970;
 loop { match pc {
 0x4d1970 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1978(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1978); }
 let mut pc: u32 = 0x4d1978;
 loop { match pc {
 0x4d1978 => {
  { let v: u32 = 0xcu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1980(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1980); }
 let mut pc: u32 = 0x4d1980;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d1980 => {
  { let v: u32 = 0x4d8978u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1990(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1990); }
 let mut pc: u32 = 0x4d1990;
 loop { match pc {
 0x4d1990 => {
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d1999); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d199b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d199b); }
 let mut pc: u32 = 0x4d199b;
 loop { match pc {
 0x4d199b => {
  { let v: u32 = cpu.r32(0xffffffc8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d19a4); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d19a6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d19a6); }
 let mut pc: u32 = 0x4d19a6;
 loop { match pc {
 0x4d19a6 => {
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d19af); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d19b1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d19b1); }
 let mut pc: u32 = 0x4d19b1;
 loop { match pc {
 0x4d19b1 => {
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_00407ab0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d19b9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d19b9); }
 let mut pc: u32 = 0x4d19b9;
 loop { match pc {
 0x4d19b9 => {
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_00424820(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d19c1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d19c1); }
 let mut pc: u32 = 0x4d19c1;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d19c1 => {
  { let v: u32 = 0x4d89a8u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d19d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d19d0); }
 let mut pc: u32 = 0x4d19d0;
 loop { match pc {
 0x4d19d0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d19d9); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d19db(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d19db); }
 let mut pc: u32 = 0x4d19db;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d19db => {
  { let v: u32 = 0x4d89f0u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d19f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d19f0); }
 let mut pc: u32 = 0x4d19f0;
 loop { match pc {
 0x4d19f0 => {
  { let v: u32 = cpu.r32(0xffffffd0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049d760(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d19f8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d19f8); }
 let mut pc: u32 = 0x4d19f8;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d19f8 => {
  { let v: u32 = 0x4d8a18u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1a10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1a10); }
 let mut pc: u32 = 0x4d1a10;
 loop { match pc {
 0x4d1a10 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049d760(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1a18(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1a18); }
 let mut pc: u32 = 0x4d1a18;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d1a18 => {
  { let v: u32 = 0x4d8a40u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1a30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1a30); }
 let mut pc: u32 = 0x4d1a30;
 loop { match pc {
 0x4d1a30 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1a38(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1a38); }
 let mut pc: u32 = 0x4d1a38;
 loop { match pc {
 0x4d1a38 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1a40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1a40); }
 let mut pc: u32 = 0x4d1a40;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d1a40 => {
  { let v: u32 = 0x4d8a68u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1a50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1a50); }
 let mut pc: u32 = 0x4d1a50;
 loop { match pc {
 0x4d1a50 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d1a59); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1a5b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1a5b); }
 let mut pc: u32 = 0x4d1a5b;
 loop { match pc {
 0x4d1a5b => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d1a64); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1a66(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1a66); }
 let mut pc: u32 = 0x4d1a66;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d1a66 => {
  { let v: u32 = 0x4d8a98u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1a70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1a70); }
 let mut pc: u32 = 0x4d1a70;
 loop { match pc {
 0x4d1a70 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d1a79); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1a7b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1a7b); }
 let mut pc: u32 = 0x4d1a7b;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d1a7b => {
  { let v: u32 = 0x4d8ac8u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1a90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1a90); }
 let mut pc: u32 = 0x4d1a90;
 loop { match pc {
 0x4d1a90 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_00412d50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1a98(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1a98); }
 let mut pc: u32 = 0x4d1a98;
 loop { match pc {
 0x4d1a98 => {
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1aa0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1aa0); }
 let mut pc: u32 = 0x4d1aa0;
 loop { match pc {
 0x4d1aa0 => {
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1aa8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1aa8); }
 let mut pc: u32 = 0x4d1aa8;
 loop { match pc {
 0x4d1aa8 => {
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1ab0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1ab0); }
 let mut pc: u32 = 0x4d1ab0;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d1ab0 => {
  { let v: u32 = 0x4d8af0u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1ac0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1ac0); }
 let mut pc: u32 = 0x4d1ac0;
 loop { match pc {
 0x4d1ac0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d1ac9); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1acb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1acb); }
 let mut pc: u32 = 0x4d1acb;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d1acb => {
  { let v: u32 = 0x4d8b30u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1ae0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1ae0); }
 let mut pc: u32 = 0x4d1ae0;
 loop { match pc {
 0x4d1ae0 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1ae8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1ae8); }
 let mut pc: u32 = 0x4d1ae8;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d1ae8 => {
  { let v: u32 = 0x4d8b58u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1b00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1b00); }
 let mut pc: u32 = 0x4d1b00;
 loop { match pc {
 0x4d1b00 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1b08(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1b08); }
 let mut pc: u32 = 0x4d1b08;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d1b08 => {
  { let v: u32 = 0x4d8b80u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1b20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1b20); }
 let mut pc: u32 = 0x4d1b20;
 loop { match pc {
 0x4d1b20 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1b28(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1b28); }
 let mut pc: u32 = 0x4d1b28;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d1b28 => {
  { let v: u32 = 0x4d8ba8u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1b40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1b40); }
 let mut pc: u32 = 0x4d1b40;
 loop { match pc {
 0x4d1b40 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1b48(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1b48); }
 let mut pc: u32 = 0x4d1b48;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d1b48 => {
  { let v: u32 = 0x4d8bd0u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1b60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1b60); }
 let mut pc: u32 = 0x4d1b60;
 loop { match pc {
 0x4d1b60 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1b68(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1b68); }
 let mut pc: u32 = 0x4d1b68;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d1b68 => {
  { let v: u32 = 0x4d8bf8u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1b80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1b80); }
 let mut pc: u32 = 0x4d1b80;
 loop { match pc {
 0x4d1b80 => {
  { let v: u32 = cpu.r32(0xffffffb0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1b88(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1b88); }
 let mut pc: u32 = 0x4d1b88;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d1b88 => {
  { let v: u32 = 0x4d8c20u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1ba0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1ba0); }
 let mut pc: u32 = 0x4d1ba0;
 loop { match pc {
 0x4d1ba0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d1ba9); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1bab(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1bab); }
 let mut pc: u32 = 0x4d1bab;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d1bab => {
  { let v: u32 = 0x4d8c48u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1bc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1bc0); }
 let mut pc: u32 = 0x4d1bc0;
 loop { match pc {
 0x4d1bc0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049d760(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1bc8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1bc8); }
 let mut pc: u32 = 0x4d1bc8;
 loop { match pc {
 0x4d1bc8 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x168u32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1bd6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1bd6); }
 let mut pc: u32 = 0x4d1bd6;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d1bd6 => {
  { let v: u32 = 0x4d8c70u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1be0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1be0); }
 let mut pc: u32 = 0x4d1be0;
 loop { match pc {
 0x4d1be0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049d760(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1be8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1be8); }
 let mut pc: u32 = 0x4d1be8;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d1be8 => {
  { let v: u32 = 0x4d8ca0u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1c00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1c00); }
 let mut pc: u32 = 0x4d1c00;
 loop { match pc {
 0x4d1c00 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1c08(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1c08); }
 let mut pc: u32 = 0x4d1c08;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d1c08 => {
  { let v: u32 = 0x4d8cc8u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1c20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1c20); }
 let mut pc: u32 = 0x4d1c20;
 loop { match pc {
 0x419bd0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x419bf1; continue; }
  pc = 0x419bdb; continue;
 }
 0x419bdb => {
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x419bf1; continue; }
  pc = 0x419bdf; continue;
 }
 0x419bdf => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x419be8); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x419bdb; continue; }
  pc = 0x419bf1; continue;
 }
 0x419bf1 => {
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d1c20 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x419bd0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1c28(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1c28); }
 let mut pc: u32 = 0x4d1c28;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d1c28 => {
  { let v: u32 = 0x4d8cf0u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1c40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1c40); }
 let mut pc: u32 = 0x4d1c40;
 loop { match pc {
 0x4d1c40 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d1c49); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1c4b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1c4b); }
 let mut pc: u32 = 0x4d1c4b;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d1c4b => {
  { let v: u32 = 0x4d8d18u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1c60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1c60); }
 let mut pc: u32 = 0x4d1c60;
 loop { match pc {
 0x4d1c60 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_00424820(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1c68(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1c68); }
 let mut pc: u32 = 0x4d1c68;
 loop { match pc {
 0x4d1c68 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xcu32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1c73(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1c73); }
 let mut pc: u32 = 0x4d1c73;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d1c73 => {
  { let v: u32 = 0x4d8d40u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1c80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1c80); }
 let mut pc: u32 = 0x4d1c80;
 loop { match pc {
 0x4d1c80 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_00424820(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1c88(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1c88); }
 let mut pc: u32 = 0x4d1c88;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d1c88 => {
  { let v: u32 = 0x4d8d70u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1ca0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1ca0); }
 let mut pc: u32 = 0x4d1ca0;
 loop { match pc {
 0x4d1ca0 => {
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_004a4940(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1ca8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1ca8); }
 let mut pc: u32 = 0x4d1ca8;
 loop { match pc {
 0x4d1ca8 => {
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_004a4940(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1cb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1cb0); }
 let mut pc: u32 = 0x4d1cb0;
 loop { match pc {
 0x4d1cb0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d1cb9); f_00434280(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1cbb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1cbb); }
 let mut pc: u32 = 0x4d1cbb;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d1cbb => {
  { let v: u32 = 0x4d8d98u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1cd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1cd0); }
 let mut pc: u32 = 0x4d1cd0;
 loop { match pc {
 0x4d1cd0 => {
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_004a4940(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1cd8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1cd8); }
 let mut pc: u32 = 0x4d1cd8;
 loop { match pc {
 0x4d1cd8 => {
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_004a4940(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1ce0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1ce0); }
 let mut pc: u32 = 0x4d1ce0;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d1ce0 => {
  { let v: u32 = 0x4d8dd0u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1cf0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1cf0); }
 let mut pc: u32 = 0x4d1cf0;
 loop { match pc {
 0x4d1cf0 => {
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d1cf9); f_00434280(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1cfb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1cfb); }
 let mut pc: u32 = 0x4d1cfb;
 loop { match pc {
 0x4d1cfb => {
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d1d04); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1d06(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1d06); }
 let mut pc: u32 = 0x4d1d06;
 loop { match pc {
 0x4d1d06 => {
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_00407ab0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1d0e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1d0e); }
 let mut pc: u32 = 0x4d1d0e;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d1d0e => {
  { let v: u32 = 0x4d8e00u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1d20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1d20); }
 let mut pc: u32 = 0x4d1d20;
 loop { match pc {
 0x4d1d20 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d1d29); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1d2b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1d2b); }
 let mut pc: u32 = 0x4d1d2b;
 loop { match pc {
 0x4d1d2b => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_00437a70(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1d33(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1d33); }
 let mut pc: u32 = 0x4d1d33;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d1d33 => {
  { let v: u32 = 0x4d8e38u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1d40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1d40); }
 let mut pc: u32 = 0x4d1d40;
 loop { match pc {
 0x4d1d40 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_00437a70(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1d48(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1d48); }
 let mut pc: u32 = 0x4d1d48;
 loop { match pc {
 0x4d1d48 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x8u32); cpu.ecx = v; }
  f_0049a160(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1d53(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1d53); }
 let mut pc: u32 = 0x4d1d53;
 loop { match pc {
 0x4d1d53 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_00436830(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1d5b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1d5b); }
 let mut pc: u32 = 0x4d1d5b;
 loop { match pc {
 0x4d1d5b => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x50u32); cpu.ecx = v; }
  f_00436830(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1d66(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1d66); }
 let mut pc: u32 = 0x4d1d66;
 loop { match pc {
 0x41b150 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x41b15f; continue; }
  pc = 0x41b159; continue;
 }
 0x41b159 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = 0x3u32; cpu.push(v); }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(0x41b15f); cpu.call(t);
  pc = 0x41b15f; continue;
 }
 0x41b15f => {
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d1d66 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0xa0u32); cpu.ecx = v; }
  pc = 0x41b150; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1d74(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1d74); }
 let mut pc: u32 = 0x4d1d74;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d1d74 => {
  { let v: u32 = 0x4d8e68u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1d80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1d80); }
 let mut pc: u32 = 0x4d1d80;
 loop { match pc {
 0x4d1d80 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d1d89); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1d8b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1d8b); }
 let mut pc: u32 = 0x4d1d8b;
 loop { match pc {
 0x4d1d8b => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_00436830(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1d93(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1d93); }
 let mut pc: u32 = 0x4d1d93;
 loop { match pc {
 0x4d1d93 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x50u32); cpu.ecx = v; }
  f_00436830(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1d9e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1d9e); }
 let mut pc: u32 = 0x4d1d9e;
 loop { match pc {
 0x41b150 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x41b15f; continue; }
  pc = 0x41b159; continue;
 }
 0x41b159 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = 0x3u32; cpu.push(v); }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(0x41b15f); cpu.call(t);
  pc = 0x41b15f; continue;
 }
 0x41b15f => {
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d1d9e => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0xa0u32); cpu.ecx = v; }
  pc = 0x41b150; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1dac(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1dac); }
 let mut pc: u32 = 0x4d1dac;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d1dac => {
  { let v: u32 = 0x4d8eb0u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1dc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1dc0); }
 let mut pc: u32 = 0x4d1dc0;
 loop { match pc {
 0x4d1dc0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d1dc9); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1dcb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1dcb); }
 let mut pc: u32 = 0x4d1dcb;
 loop { match pc {
 0x4d1dcb => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d1dd4); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1dd6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1dd6); }
 let mut pc: u32 = 0x4d1dd6;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d1dd6 => {
  { let v: u32 = 0x4d8ef0u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1de0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1de0); }
 let mut pc: u32 = 0x4d1de0;
 loop { match pc {
 0x4d1de0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d1de9); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1deb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1deb); }
 let mut pc: u32 = 0x4d1deb;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d1deb => {
  { let v: u32 = 0x4d8f20u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1e00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1e00); }
 let mut pc: u32 = 0x4d1e00;
 loop { match pc {
 0x4d1e00 => {
  { let v = 0x49a0c0u32; cpu.push(v); }
  { let v = 0x40u32; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v: u32 = 0xfffffef4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d1e15); f_004c21c2(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1e16(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1e16); }
 let mut pc: u32 = 0x4d1e16;
 loop { match pc {
 0x4d1e16 => {
  { let v: u32 = 0xfffffeccu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1e21(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1e21); }
 let mut pc: u32 = 0x4d1e21;
 loop { match pc {
 0x4d1e21 => {
  { let v: u32 = 0xfffffed0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1e2c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1e2c); }
 let mut pc: u32 = 0x4d1e2c;
 loop { match pc {
 0x4d1e2c => {
  { let v: u32 = 0xfffffef0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1e37(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1e37); }
 let mut pc: u32 = 0x4d1e37;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d1e37 => {
  { let v: u32 = 0x4d8f48u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1e50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1e50); }
 let mut pc: u32 = 0x4d1e50;
 loop { match pc {
 0x4d1e50 => {
  { let v: u32 = 0xffffefe8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1e5b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1e5b); }
 let mut pc: u32 = 0x4d1e5b;
 loop { match pc {
 0x4d1e5b => {
  { let v: u32 = 0xffffefe4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1e66(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1e66); }
 let mut pc: u32 = 0x4d1e66;
 loop { match pc {
 0x4d1e66 => {
  { let v = 0x49a0c0u32; cpu.push(v); }
  { let v = 0x400u32; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v: u32 = 0xffffeff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d1e7e); f_004c21c2(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1e7f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1e7f); }
 let mut pc: u32 = 0x4d1e7f;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d1e7f => {
  { let v: u32 = 0x4d8f88u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1e90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1e90); }
 let mut pc: u32 = 0x4d1e90;
 loop { match pc {
 0x4d1e90 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_00424820(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1e98(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1e98); }
 let mut pc: u32 = 0x4d1e98;
 loop { match pc {
 0x4d1e98 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xcu32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1ea3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1ea3); }
 let mut pc: u32 = 0x4d1ea3;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d1ea3 => {
  { let v: u32 = 0x4d8fc0u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1eb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1eb0); }
 let mut pc: u32 = 0x4d1eb0;
 loop { match pc {
 0x4d1eb0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_00424820(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1eb8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1eb8); }
 let mut pc: u32 = 0x4d1eb8;
 loop { match pc {
 0x4d1eb8 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xcu32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1ec3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1ec3); }
 let mut pc: u32 = 0x4d1ec3;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d1ec3 => {
  { let v: u32 = 0x4d8ff0u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1ed0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1ed0); }
 let mut pc: u32 = 0x4d1ed0;
 loop { match pc {
 0x4d1ed0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d1ed9); f_00434280(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1edb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1edb); }
 let mut pc: u32 = 0x4d1edb;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d1edb => {
  { let v: u32 = 0x4d9020u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1ef0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1ef0); }
 let mut pc: u32 = 0x4d1ef0;
 loop { match pc {
 0x4d1ef0 => {
  { let v: u32 = 0xffffffd4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1ef8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1ef8); }
 let mut pc: u32 = 0x4d1ef8;
 loop { match pc {
 0x4d1ef8 => {
  { let v: u32 = 0xffffffd8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1f00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1f00); }
 let mut pc: u32 = 0x4d1f00;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d1f00 => {
  { let v: u32 = 0x4d9048u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1f10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1f10); }
 let mut pc: u32 = 0x4d1f10;
 loop { match pc {
 0x4d1f10 => {
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1f18(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1f18); }
 let mut pc: u32 = 0x4d1f18;
 loop { match pc {
 0x4d1f18 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1f20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1f20); }
 let mut pc: u32 = 0x4d1f20;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d1f20 => {
  { let v: u32 = 0x4d9078u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1f30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1f30); }
 let mut pc: u32 = 0x4d1f30;
 loop { match pc {
 0x4d1f30 => {
  { let v: u32 = 0xfffffbecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1f3b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1f3b); }
 let mut pc: u32 = 0x4d1f3b;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d1f3b => {
  { let v: u32 = 0x4d90a8u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1f50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1f50); }
 let mut pc: u32 = 0x4d1f50;
 loop { match pc {
 0x4d1f50 => {
  { let v: u32 = 0xffffffdcu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1f58(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1f58); }
 let mut pc: u32 = 0x4d1f58;
 loop { match pc {
 0x4d1f58 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1f60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1f60); }
 let mut pc: u32 = 0x4d1f60;
 loop { match pc {
 0x4d1f60 => {
  { let v: u32 = 0xffffffd8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1f68(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1f68); }
 let mut pc: u32 = 0x4d1f68;
 loop { match pc {
 0x4d1f68 => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1f70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1f70); }
 let mut pc: u32 = 0x4d1f70;
 loop { match pc {
 0x4d1f70 => {
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1f78(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1f78); }
 let mut pc: u32 = 0x4d1f78;
 loop { match pc {
 0x4d1f78 => {
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1f80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1f80); }
 let mut pc: u32 = 0x4d1f80;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d1f80 => {
  { let v: u32 = 0x4d90d0u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1f90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1f90); }
 let mut pc: u32 = 0x4d1f90;
 loop { match pc {
 0x4d1f90 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d1f99); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1f9b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1f9b); }
 let mut pc: u32 = 0x4d1f9b;
 loop { match pc {
 0x4d1f9b => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d1fa4); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1fa6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1fa6); }
 let mut pc: u32 = 0x4d1fa6;
 loop { match pc {
 0x4d1fa6 => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d1faf); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1fb1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1fb1); }
 let mut pc: u32 = 0x4d1fb1;
 loop { match pc {
 0x4d1fb1 => {
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d1fba); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1fbc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1fbc); }
 let mut pc: u32 = 0x4d1fbc;
 loop { match pc {
 0x4d1fbc => {
  { let v: u32 = cpu.r32(0xffffffd0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d1fc5); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1fc7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1fc7); }
 let mut pc: u32 = 0x4d1fc7;
 loop { match pc {
 0x4c1cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1ce6); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d1fc7 => {
  { let v: u32 = 0x4d9120u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1fe0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1fe0); }
 let mut pc: u32 = 0x4d1fe0;
 loop { match pc {
 0x4d1fe0 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_00424820(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1fe8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1fe8); }
 let mut pc: u32 = 0x4d1fe8;
 loop { match pc {
 0x4d1fe8 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_004a4940(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1ff0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1ff0); }
 let mut pc: u32 = 0x4d1ff0;
 loop { match pc {
 0x4d1ff0 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x30u32); cpu.ecx = v; }
  f_004a4940(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1ffb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1ffb); }
 let mut pc: u32 = 0x4d1ffb;
 loop { match pc {
 0x4d1ffb => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d2004); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2006(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2006); }
 let mut pc: u32 = 0x4d2006;
 loop { match pc {
 0x4d2006 => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d200f); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
