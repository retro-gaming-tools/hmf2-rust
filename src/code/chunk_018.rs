#![allow(warnings)]
use recomp_runtime::Cpu;
use super::*;

pub fn f_004d3e0b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d3e0b); }
 let mut pc: u32 = 0x4d3e0b;
 loop { match pc {
 0x4d3e0b => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d3e14); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d3e16(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d3e16); }
 let mut pc: u32 = 0x4d3e16;
 loop { match pc {
 0x4d3e16 => {
  { let v: u32 = 0xffffffacu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_00424820(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d3e1e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d3e1e); }
 let mut pc: u32 = 0x4d3e1e;
 loop { match pc {
 0x4d3e1e => {
  { let v: u32 = 0xffffffb8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d3e26(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d3e26); }
 let mut pc: u32 = 0x4d3e26;
 loop { match pc {
 0x4d3e26 => {
  { let v: u32 = 0xffffffacu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_00407ab0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d3e2e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d3e2e); }
 let mut pc: u32 = 0x4d3e2e;
 loop { match pc {
 0x4d3e2e => {
  { let v: u32 = 0xffffffacu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_00424820(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d3e36(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d3e36); }
 let mut pc: u32 = 0x4d3e36;
 loop { match pc {
 0x4d3e36 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d3e3f); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d3e41(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d3e41); }
 let mut pc: u32 = 0x4d3e41;
 loop { match pc {
 0x4d3e41 => {
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_00424820(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d3e49(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d3e49); }
 let mut pc: u32 = 0x4d3e49;
 loop { match pc {
 0x4d3e49 => {
  { let v: u32 = 0xffffffdcu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d3e51(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d3e51); }
 let mut pc: u32 = 0x4d3e51;
 loop { match pc {
 0x4d3e51 => {
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_00407ab0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d3e59(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d3e59); }
 let mut pc: u32 = 0x4d3e59;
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
 0x4d3e59 => {
  { let v: u32 = 0x4db400u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d3e70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d3e70); }
 let mut pc: u32 = 0x4d3e70;
 loop { match pc {
 0x4d3e70 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d3e79); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d3e7b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d3e7b); }
 let mut pc: u32 = 0x4d3e7b;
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
 0x4d3e7b => {
  { let v: u32 = 0x4db470u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d3e90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d3e90); }
 let mut pc: u32 = 0x4d3e90;
 loop { match pc {
 0x4d3e90 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049d760(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d3e98(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d3e98); }
 let mut pc: u32 = 0x4d3e98;
 loop { match pc {
 0x4d3e98 => {
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d3ea0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d3ea0); }
 let mut pc: u32 = 0x4d3ea0;
 loop { match pc {
 0x4d3ea0 => {
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d3ea8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d3ea8); }
 let mut pc: u32 = 0x4d3ea8;
 loop { match pc {
 0x4d3ea8 => {
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d3eb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d3eb0); }
 let mut pc: u32 = 0x4d3eb0;
 loop { match pc {
 0x4d3eb0 => {
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d3eb8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d3eb8); }
 let mut pc: u32 = 0x4d3eb8;
 loop { match pc {
 0x4d3eb8 => {
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d3ec0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d3ec0); }
 let mut pc: u32 = 0x4d3ec0;
 loop { match pc {
 0x4d3ec0 => {
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d3ec8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d3ec8); }
 let mut pc: u32 = 0x4d3ec8;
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
 0x4d3ec8 => {
  { let v: u32 = 0x4db498u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d3ee0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d3ee0); }
 let mut pc: u32 = 0x4d3ee0;
 loop { match pc {
 0x4d3ee0 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d3ee8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d3ee8); }
 let mut pc: u32 = 0x4d3ee8;
 loop { match pc {
 0x4d3ee8 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d3ef0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d3ef0); }
 let mut pc: u32 = 0x4d3ef0;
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
 0x4d3ef0 => {
  { let v: u32 = 0x4db4f0u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d3f00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d3f00); }
 let mut pc: u32 = 0x4d3f00;
 loop { match pc {
 0x4d3f00 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d3f08(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d3f08); }
 let mut pc: u32 = 0x4d3f08;
 loop { match pc {
 0x4d3f08 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d3f10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d3f10); }
 let mut pc: u32 = 0x4d3f10;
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
 0x4d3f10 => {
  { let v: u32 = 0x4db520u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d3f20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d3f20); }
 let mut pc: u32 = 0x4d3f20;
 loop { match pc {
 0x4d3f20 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d3f28(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d3f28); }
 let mut pc: u32 = 0x4d3f28;
 loop { match pc {
 0x4d3f28 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d3f30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d3f30); }
 let mut pc: u32 = 0x4d3f30;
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
 0x4d3f30 => {
  { let v: u32 = 0x4db550u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d3f40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d3f40); }
 let mut pc: u32 = 0x4d3f40;
 loop { match pc {
 0x4d3f40 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d3f48(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d3f48); }
 let mut pc: u32 = 0x4d3f48;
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
 0x4d3f48 => {
  { let v: u32 = 0x4db580u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d3f60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d3f60); }
 let mut pc: u32 = 0x4d3f60;
 loop { match pc {
 0x4d3f60 => {
  { let v: u32 = 0xffffffc4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d3f68(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d3f68); }
 let mut pc: u32 = 0x4d3f68;
 loop { match pc {
 0x4d3f68 => {
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d3f70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d3f70); }
 let mut pc: u32 = 0x4d3f70;
 loop { match pc {
 0x4d3f70 => {
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d3f78(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d3f78); }
 let mut pc: u32 = 0x4d3f78;
 loop { match pc {
 0x4d3f78 => {
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d3f80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d3f80); }
 let mut pc: u32 = 0x4d3f80;
 loop { match pc {
 0x4d3f80 => {
  { let v: u32 = 0xffffffccu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d3f88(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d3f88); }
 let mut pc: u32 = 0x4d3f88;
 loop { match pc {
 0x4d3f88 => {
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d3f90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d3f90); }
 let mut pc: u32 = 0x4d3f90;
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
 0x4d3f90 => {
  { let v: u32 = 0x4db5a8u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d3fa0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d3fa0); }
 let mut pc: u32 = 0x4d3fa0;
 loop { match pc {
 0x4d3fa0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d3fa9); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d3fab(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d3fab); }
 let mut pc: u32 = 0x4d3fab;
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
 0x4d3fab => {
  { let v: u32 = 0x4db5f8u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d3fc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d3fc0); }
 let mut pc: u32 = 0x4d3fc0;
 loop { match pc {
 0x4d3fc0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049d760(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d3fc8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d3fc8); }
 let mut pc: u32 = 0x4d3fc8;
 loop { match pc {
 0x4a10f0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d2958u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x4a116a; continue; }
  pc = 0x4a111f; continue;
 }
 0x4a111f => {
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x4a116a; continue; }
  pc = 0x4a1123; continue;
 }
 0x4a1123 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ebp = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x4a1164; continue; }
  pc = 0x4a112a; continue;
 }
 0x4a112a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x4a115b; continue; }
  pc = 0x4a1130; continue;
 }
 0x4a1130 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  if !cpu.sf { pc = 0x4a1155; continue; }
  pc = 0x4a1139; continue;
 }
 0x4a1139 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x4a1155; continue; }
  pc = 0x4a113d; continue;
 }
 0x4a113d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4a114c; continue; }
  pc = 0x4a1143; continue;
 }
 0x4a1143 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4a1149); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x4a114c; continue;
 }
 0x4a114c => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4a1152); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x4a1155; continue;
 }
 0x4a1155 => {
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x4a115b; continue;
 }
 0x4a115b => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4a1161); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x4a1164; continue;
 }
 0x4a1164 => {
  { cpu.and32(cpu.ebp, cpu.ebp); }
  { let v: u32 = cpu.ebp; cpu.esi = v; }
  if !cpu.zf { pc = 0x4a111f; continue; }
  pc = 0x4a116a; continue;
 }
 0x4a116a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x4a11b0; continue; }
  pc = 0x4a1185; continue;
 }
 0x4a1185 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  if !cpu.sf { pc = 0x4a11aa; continue; }
  pc = 0x4a118e; continue;
 }
 0x4a118e => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x4a11aa; continue; }
  pc = 0x4a1192; continue;
 }
 0x4a1192 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4a11a1; continue; }
  pc = 0x4a1198; continue;
 }
 0x4a1198 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4a119e); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x4a11a1; continue;
 }
 0x4a11a1 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4a11a7); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x4a11aa; continue;
 }
 0x4a11aa => {
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x4a11b0; continue;
 }
 0x4a11b0 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d3fc8 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x178u32); cpu.ecx = v; }
  pc = 0x4a10f0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d3fd6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d3fd6); }
 let mut pc: u32 = 0x4d3fd6;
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
 0x4d3fd6 => {
  { let v: u32 = 0x4db620u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d3fe0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d3fe0); }
 let mut pc: u32 = 0x4d3fe0;
 loop { match pc {
 0x4d3fe0 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049d760(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d3fe8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d3fe8); }
 let mut pc: u32 = 0x4d3fe8;
 loop { match pc {
 0x4d3fe8 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d3ff0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d3ff0); }
 let mut pc: u32 = 0x4d3ff0;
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
 0x4d3ff0 => {
  { let v: u32 = 0x4db650u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4000(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4000); }
 let mut pc: u32 = 0x4d4000;
 loop { match pc {
 0x4d4000 => {
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4008(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4008); }
 let mut pc: u32 = 0x4d4008;
 loop { match pc {
 0x4d4008 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d4011); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4013(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4013); }
 let mut pc: u32 = 0x4d4013;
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
 0x4d4013 => {
  { let v: u32 = 0x4db680u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4020(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4020); }
 let mut pc: u32 = 0x4d4020;
 loop { match pc {
 0x4d4020 => {
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4028(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4028); }
 let mut pc: u32 = 0x4d4028;
 loop { match pc {
 0x4d4028 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d4031); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4033(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4033); }
 let mut pc: u32 = 0x4d4033;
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
 0x4d4033 => {
  { let v: u32 = 0x4db6b0u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4040(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4040); }
 let mut pc: u32 = 0x4d4040;
 loop { match pc {
 0x4d4040 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d4049); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d404b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d404b); }
 let mut pc: u32 = 0x4d404b;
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
 0x4d404b => {
  { let v: u32 = 0x4db6e0u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4060(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4060); }
 let mut pc: u32 = 0x4d4060;
 loop { match pc {
 0x4d4060 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4068(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4068); }
 let mut pc: u32 = 0x4d4068;
 loop { match pc {
 0x4d4068 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d4071); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4073(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4073); }
 let mut pc: u32 = 0x4d4073;
 loop { match pc {
 0x4d4073 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d407c); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d407e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d407e); }
 let mut pc: u32 = 0x4d407e;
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
 0x4d407e => {
  { let v: u32 = 0x4db708u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4090(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4090); }
 let mut pc: u32 = 0x4d4090;
 loop { match pc {
 0x4d4090 => {
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4098(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4098); }
 let mut pc: u32 = 0x4d4098;
 loop { match pc {
 0x4d4098 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d40a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d40a0); }
 let mut pc: u32 = 0x4d40a0;
 loop { match pc {
 0x4d40a0 => {
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d40a8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d40a8); }
 let mut pc: u32 = 0x4d40a8;
 loop { match pc {
 0x4d40a8 => {
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d40b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d40b0); }
 let mut pc: u32 = 0x4d40b0;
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
 0x4d40b0 => {
  { let v: u32 = 0x4db740u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d40c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d40c0); }
 let mut pc: u32 = 0x4d40c0;
 loop { match pc {
 0x4d40c0 => {
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d40c8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d40c8); }
 let mut pc: u32 = 0x4d40c8;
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
 0x4d40c8 => {
  { let v: u32 = 0x4db780u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d40e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d40e0); }
 let mut pc: u32 = 0x4d40e0;
 loop { match pc {
 0x4d40e0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d40e9); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d40eb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d40eb); }
 let mut pc: u32 = 0x4d40eb;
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
 0x4d40eb => {
  { let v: u32 = 0x4db7a8u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4100(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4100); }
 let mut pc: u32 = 0x4d4100;
 loop { match pc {
 0x4d4100 => {
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4108(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4108); }
 let mut pc: u32 = 0x4d4108;
 loop { match pc {
 0x4d4108 => {
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4110(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4110); }
 let mut pc: u32 = 0x4d4110;
 loop { match pc {
 0x4d4110 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4118(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4118); }
 let mut pc: u32 = 0x4d4118;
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
 0x4d4118 => {
  { let v: u32 = 0x4db7d0u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4130(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4130); }
 let mut pc: u32 = 0x4d4130;
 loop { match pc {
 0x4d4130 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049d760(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4138(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4138); }
 let mut pc: u32 = 0x4d4138;
 loop { match pc {
 0x4d4138 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x160u32); cpu.ecx = v; }
  f_0049a160(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4146(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4146); }
 let mut pc: u32 = 0x4d4146;
 loop { match pc {
 0x4d4146 => {
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d414e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d414e); }
 let mut pc: u32 = 0x4d414e;
 loop { match pc {
 0x4d414e => {
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4156(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4156); }
 let mut pc: u32 = 0x4d4156;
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
 0x4d4156 => {
  { let v: u32 = 0x4db808u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4160(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4160); }
 let mut pc: u32 = 0x4d4160;
 loop { match pc {
 0x4d4160 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049d760(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4168(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4168); }
 let mut pc: u32 = 0x4d4168;
 loop { match pc {
 0x4d4168 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x160u32); cpu.ecx = v; }
  f_0049a160(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4176(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4176); }
 let mut pc: u32 = 0x4d4176;
 loop { match pc {
 0x4d4176 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d417e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d417e); }
 let mut pc: u32 = 0x4d417e;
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
 0x4d417e => {
  { let v: u32 = 0x4db848u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4190(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4190); }
 let mut pc: u32 = 0x4d4190;
 loop { match pc {
 0x4d4190 => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4198(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4198); }
 let mut pc: u32 = 0x4d4198;
 loop { match pc {
 0x4d4198 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d41a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d41a0); }
 let mut pc: u32 = 0x4d41a0;
 loop { match pc {
 0x4d41a0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d41a9); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d41ab(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d41ab); }
 let mut pc: u32 = 0x4d41ab;
 loop { match pc {
 0x4d41ab => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d41b3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d41b3); }
 let mut pc: u32 = 0x4d41b3;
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
 0x4d41b3 => {
  { let v: u32 = 0x4db880u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d41c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d41c0); }
 let mut pc: u32 = 0x4d41c0;
 loop { match pc {
 0x4d41c0 => {
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d41c8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d41c8); }
 let mut pc: u32 = 0x4d41c8;
 loop { match pc {
 0x4d41c8 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d41d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d41d0); }
 let mut pc: u32 = 0x4d41d0;
 loop { match pc {
 0x4d41d0 => {
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d41d8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d41d8); }
 let mut pc: u32 = 0x4d41d8;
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
 0x4d41d8 => {
  { let v: u32 = 0x4db8c0u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d41f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d41f0); }
 let mut pc: u32 = 0x4d41f0;
 loop { match pc {
 0x4d41f0 => {
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d41f8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d41f8); }
 let mut pc: u32 = 0x4d41f8;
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
 0x4d41f8 => {
  { let v: u32 = 0x4db8f8u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4210(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4210); }
 let mut pc: u32 = 0x4d4210;
 loop { match pc {
 0x4d4210 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d4219); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d421b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d421b); }
 let mut pc: u32 = 0x4d421b;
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
 0x4d421b => {
  { let v: u32 = 0x4db920u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4230(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4230); }
 let mut pc: u32 = 0x4d4230;
 loop { match pc {
 0x4d4230 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049d760(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4238(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4238); }
 let mut pc: u32 = 0x4d4238;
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
 0x4d4238 => {
  { let v: u32 = 0x4db948u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4250(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4250); }
 let mut pc: u32 = 0x4d4250;
 loop { match pc {
 0x4d4250 => {
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4258(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4258); }
 let mut pc: u32 = 0x4d4258;
 loop { match pc {
 0x4d4258 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4260(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4260); }
 let mut pc: u32 = 0x4d4260;
 loop { match pc {
 0x4d4260 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4268(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4268); }
 let mut pc: u32 = 0x4d4268;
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
 0x4d4268 => {
  { let v: u32 = 0x4db970u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4280(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4280); }
 let mut pc: u32 = 0x4d4280;
 loop { match pc {
 0x4d4280 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d4289); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d428b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d428b); }
 let mut pc: u32 = 0x4d428b;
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
 0x4d428b => {
  { let v: u32 = 0x4db9a8u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d42a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d42a0); }
 let mut pc: u32 = 0x4d42a0;
 loop { match pc {
 0x4d42a0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049d760(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d42a8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d42a8); }
 let mut pc: u32 = 0x4d42a8;
 loop { match pc {
 0x4d42a8 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x160u32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d42b6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d42b6); }
 let mut pc: u32 = 0x4d42b6;
 loop { match pc {
 0x4d42b6 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x164u32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d42c4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d42c4); }
 let mut pc: u32 = 0x4d42c4;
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
 0x4d42c4 => {
  { let v: u32 = 0x4db9d0u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d42d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d42d0); }
 let mut pc: u32 = 0x4d42d0;
 loop { match pc {
 0x4d42d0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049d760(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d42d8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d42d8); }
 let mut pc: u32 = 0x4d42d8;
 loop { match pc {
 0x4d42d8 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x160u32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d42e6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d42e6); }
 let mut pc: u32 = 0x4d42e6;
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
 0x4d42e6 => {
  { let v: u32 = 0x4dba08u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d42f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d42f0); }
 let mut pc: u32 = 0x4d42f0;
 loop { match pc {
 0x4d42f0 => {
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d42f8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d42f8); }
 let mut pc: u32 = 0x4d42f8;
 loop { match pc {
 0x4d42f8 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4300(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4300); }
 let mut pc: u32 = 0x4d4300;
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
 0x4d4300 => {
  { let v: u32 = 0x4dba38u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4310(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4310); }
 let mut pc: u32 = 0x4d4310;
 loop { match pc {
 0x4d4310 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4318(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4318); }
 let mut pc: u32 = 0x4d4318;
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
 0x4d4318 => {
  { let v: u32 = 0x4dba68u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4330(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4330); }
 let mut pc: u32 = 0x4d4330;
 loop { match pc {
 0x4d4330 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4338(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4338); }
 let mut pc: u32 = 0x4d4338;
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
 0x4d4338 => {
  { let v: u32 = 0x4dba90u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4350(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4350); }
 let mut pc: u32 = 0x4d4350;
 loop { match pc {
 0x4d4350 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d4359); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d435b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d435b); }
 let mut pc: u32 = 0x4d435b;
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
 0x4d435b => {
  { let v: u32 = 0x4dbab8u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4370(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4370); }
 let mut pc: u32 = 0x4d4370;
 loop { match pc {
 0x4d4370 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_004ae8c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4378(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4378); }
 let mut pc: u32 = 0x4d4378;
 loop { match pc {
 0x4d4378 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x168u32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4386(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4386); }
 let mut pc: u32 = 0x4d4386;
 loop { match pc {
 0x4d4386 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x178u32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4394(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4394); }
 let mut pc: u32 = 0x4d4394;
 loop { match pc {
 0x4d4394 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x17cu32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d43a2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d43a2); }
 let mut pc: u32 = 0x4d43a2;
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
 0x4d43a2 => {
  { let v: u32 = 0x4dbae0u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d43b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d43b0); }
 let mut pc: u32 = 0x4d43b0;
 loop { match pc {
 0x4d43b0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_004ae8c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d43b8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d43b8); }
 let mut pc: u32 = 0x4d43b8;
 loop { match pc {
 0x4d43b8 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x168u32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d43c6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d43c6); }
 let mut pc: u32 = 0x4d43c6;
 loop { match pc {
 0x4d43c6 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x178u32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d43d4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d43d4); }
 let mut pc: u32 = 0x4d43d4;
 loop { match pc {
 0x4d43d4 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x17cu32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d43e2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d43e2); }
 let mut pc: u32 = 0x4d43e2;
 loop { match pc {
 0x4d43e2 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049d760(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d43ea(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d43ea); }
 let mut pc: u32 = 0x4d43ea;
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
 0x4d43ea => {
  { let v: u32 = 0x4dbb20u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4400(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4400); }
 let mut pc: u32 = 0x4d4400;
 loop { match pc {
 0x4d4400 => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4408(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4408); }
 let mut pc: u32 = 0x4d4408;
 loop { match pc {
 0x4d4408 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4410(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4410); }
 let mut pc: u32 = 0x4d4410;
 loop { match pc {
 0x4d4410 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_004ae8c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4418(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4418); }
 let mut pc: u32 = 0x4d4418;
 loop { match pc {
 0x4d4418 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x168u32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4426(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4426); }
 let mut pc: u32 = 0x4d4426;
 loop { match pc {
 0x4d4426 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x178u32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4434(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4434); }
 let mut pc: u32 = 0x4d4434;
 loop { match pc {
 0x4d4434 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x17cu32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4442(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4442); }
 let mut pc: u32 = 0x4d4442;
 loop { match pc {
 0x4d4442 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x180u32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4450(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4450); }
 let mut pc: u32 = 0x4d4450;
 loop { match pc {
 0x4d4450 => {
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4458(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4458); }
 let mut pc: u32 = 0x4d4458;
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
 0x4d4458 => {
  { let v: u32 = 0x4dbb68u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4470(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4470); }
 let mut pc: u32 = 0x4d4470;
 loop { match pc {
 0x4d4470 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4478(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4478); }
 let mut pc: u32 = 0x4d4478;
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
 0x4d4478 => {
  { let v: u32 = 0x4dbbc8u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4490(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4490); }
 let mut pc: u32 = 0x4d4490;
 loop { match pc {
 0x4d4490 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4498(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4498); }
 let mut pc: u32 = 0x4d4498;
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
 0x4d4498 => {
  { let v: u32 = 0x4dbbf0u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d44b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d44b0); }
 let mut pc: u32 = 0x4d44b0;
 loop { match pc {
 0x4d44b0 => {
  { let v: u32 = 0xffffffc0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d44b8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d44b8); }
 let mut pc: u32 = 0x4d44b8;
 loop { match pc {
 0x4d44b8 => {
  { let v: u32 = 0xffffffbcu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d44c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d44c0); }
 let mut pc: u32 = 0x4d44c0;
 loop { match pc {
 0x4d44c0 => {
  { let v: u32 = 0xffffffb8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d44c8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d44c8); }
 let mut pc: u32 = 0x4d44c8;
 loop { match pc {
 0x4d44c8 => {
  { let v: u32 = 0xffffffb4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d44d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d44d0); }
 let mut pc: u32 = 0x4d44d0;
 loop { match pc {
 0x4d44d0 => {
  { let v: u32 = 0xffffffb4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d44d8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d44d8); }
 let mut pc: u32 = 0x4d44d8;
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
 0x4d44d8 => {
  { let v: u32 = 0x4dbc18u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d44f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d44f0); }
 let mut pc: u32 = 0x4d44f0;
 loop { match pc {
 0x4d44f0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d44f9); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d44fb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d44fb); }
 let mut pc: u32 = 0x4d44fb;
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
 0x4d44fb => {
  { let v: u32 = 0x4dbc60u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4510(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4510); }
 let mut pc: u32 = 0x4d4510;
 loop { match pc {
 0x4d4510 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d4519); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d451b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d451b); }
 let mut pc: u32 = 0x4d451b;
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
 0x4d451b => {
  { let v: u32 = 0x4dbc88u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4530(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4530); }
 let mut pc: u32 = 0x4d4530;
 loop { match pc {
 0x4d4530 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049d760(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4538(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4538); }
 let mut pc: u32 = 0x4d4538;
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
 0x4d4538 => {
  { let v: u32 = 0x4dbcb0u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4550(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4550); }
 let mut pc: u32 = 0x4d4550;
 loop { match pc {
 0x4d4550 => {
  { let v: u32 = cpu.r32(0xffffffc0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d4559); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d455b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d455b); }
 let mut pc: u32 = 0x4d455b;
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
 0x4d455b => {
  { let v: u32 = 0x4dbcd8u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4570(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4570); }
 let mut pc: u32 = 0x4d4570;
 loop { match pc {
 0x4d4570 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d4579); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d457b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d457b); }
 let mut pc: u32 = 0x4d457b;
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
 0x4d457b => {
  { let v: u32 = 0x4dbd00u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4590(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4590); }
 let mut pc: u32 = 0x4d4590;
 loop { match pc {
 0x4d4590 => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049d760(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4598(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4598); }
 let mut pc: u32 = 0x4d4598;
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
 0x4d4598 => {
  { let v: u32 = 0x4dbd28u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d45b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d45b0); }
 let mut pc: u32 = 0x4d45b0;
 loop { match pc {
 0x4d45b0 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049d760(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d45b8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d45b8); }
 let mut pc: u32 = 0x4d45b8;
 loop { match pc {
 0x4d45b8 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x160u32); cpu.ecx = v; }
  f_0049a160(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d45c6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d45c6); }
 let mut pc: u32 = 0x4d45c6;
 loop { match pc {
 0x4d45c6 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d45ce(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d45ce); }
 let mut pc: u32 = 0x4d45ce;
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
 0x4d45ce => {
  { let v: u32 = 0x4dbd50u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d45e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d45e0); }
 let mut pc: u32 = 0x4d45e0;
 loop { match pc {
 0x4d45e0 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d45e8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d45e8); }
 let mut pc: u32 = 0x4d45e8;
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
 0x4d45e8 => {
  { let v: u32 = 0x4dbd88u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4600(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4600); }
 let mut pc: u32 = 0x4d4600;
 loop { match pc {
 0x4d4600 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d4609); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d460b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d460b); }
 let mut pc: u32 = 0x4d460b;
 loop { match pc {
 0x4d460b => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4613(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4613); }
 let mut pc: u32 = 0x4d4613;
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
 0x4d4613 => {
  { let v: u32 = 0x4dbdb0u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4620(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4620); }
 let mut pc: u32 = 0x4d4620;
 loop { match pc {
 0x4d4620 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d4629); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d462b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d462b); }
 let mut pc: u32 = 0x4d462b;
 loop { match pc {
 0x4d462b => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4633(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4633); }
 let mut pc: u32 = 0x4d4633;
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
 0x4d4633 => {
  { let v: u32 = 0x4dbde0u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4640(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4640); }
 let mut pc: u32 = 0x4d4640;
 loop { match pc {
 0x4d4640 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d4649); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d464b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d464b); }
 let mut pc: u32 = 0x4d464b;
 loop { match pc {
 0x4d464b => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4653(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4653); }
 let mut pc: u32 = 0x4d4653;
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
 0x4d4653 => {
  { let v: u32 = 0x4dbe10u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4660(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4660); }
 let mut pc: u32 = 0x4d4660;
 loop { match pc {
 0x4d4660 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d4669); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d466b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d466b); }
 let mut pc: u32 = 0x4d466b;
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
 0x4d466b => {
  { let v: u32 = 0x4dbe40u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4680(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4680); }
 let mut pc: u32 = 0x4d4680;
 loop { match pc {
 0x4d4680 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4688(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4688); }
 let mut pc: u32 = 0x4d4688;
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
 0x4d4688 => {
  { let v: u32 = 0x4dbe68u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d46a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d46a0); }
 let mut pc: u32 = 0x4d46a0;
 loop { match pc {
 0x4d46a0 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d46a8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d46a8); }
 let mut pc: u32 = 0x4d46a8;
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
 0x4d46a8 => {
  { let v: u32 = 0x4dbe90u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d46c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d46c0); }
 let mut pc: u32 = 0x4d46c0;
 loop { match pc {
 0x4d46c0 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d46c8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d46c8); }
 let mut pc: u32 = 0x4d46c8;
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
 0x4d46c8 => {
  { let v: u32 = 0x4dbeb8u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d46e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d46e0); }
 let mut pc: u32 = 0x4d46e0;
 loop { match pc {
 0x4d46e0 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d46e8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d46e8); }
 let mut pc: u32 = 0x4d46e8;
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
 0x4d46e8 => {
  { let v: u32 = 0x4dbee0u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4700(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4700); }
 let mut pc: u32 = 0x4d4700;
 loop { match pc {
 0x4d4700 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d4709); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d470b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d470b); }
 let mut pc: u32 = 0x4d470b;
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
 0x4d470b => {
  { let v: u32 = 0x4dbf08u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4720(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4720); }
 let mut pc: u32 = 0x4d4720;
 loop { match pc {
 0x4d4720 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049d760(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4728(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4728); }
 let mut pc: u32 = 0x4d4728;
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
 0x4d4728 => {
  { let v: u32 = 0x4dbf30u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4740(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4740); }
 let mut pc: u32 = 0x4d4740;
 loop { match pc {
 0x4d4740 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049d760(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4748(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4748); }
 let mut pc: u32 = 0x4d4748;
 loop { match pc {
 0x4d4748 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x178u32); cpu.ecx = v; }
  f_004392c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4756(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4756); }
 let mut pc: u32 = 0x4d4756;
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
 0x4d4756 => {
  { let v: u32 = 0x4dbf58u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4760(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4760); }
 let mut pc: u32 = 0x4d4760;
 loop { match pc {
 0x4d4760 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d4769); f_00434280(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d476b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d476b); }
 let mut pc: u32 = 0x4d476b;
 loop { match pc {
 0x4d476b => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d4774); f_00434280(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4776(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4776); }
 let mut pc: u32 = 0x4d4776;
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
 0x4d4776 => {
  { let v: u32 = 0x4dbf88u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4780(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4780); }
 let mut pc: u32 = 0x4d4780;
 loop { match pc {
 0x4d4780 => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d4789); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d478b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d478b); }
 let mut pc: u32 = 0x4d478b;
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
 0x4d478b => {
  { let v: u32 = 0x4dbfb8u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d47a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d47a0); }
 let mut pc: u32 = 0x4d47a0;
 loop { match pc {
 0x4d47a0 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d47a8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d47a8); }
 let mut pc: u32 = 0x4d47a8;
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
 0x4d47a8 => {
  { let v: u32 = 0x4dbfe0u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d47c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d47c0); }
 let mut pc: u32 = 0x4d47c0;
 loop { match pc {
 0x4d47c0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d47c9); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d47cb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d47cb); }
 let mut pc: u32 = 0x4d47cb;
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
 0x4d47cb => {
  { let v: u32 = 0x4dc008u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d47e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d47e0); }
 let mut pc: u32 = 0x4d47e0;
 loop { match pc {
 0x4d47e0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049d760(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d47e8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d47e8); }
 let mut pc: u32 = 0x4d47e8;
 loop { match pc {
 0x4d47e8 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x170u32); cpu.ecx = v; }
  f_0049a160(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d47f6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d47f6); }
 let mut pc: u32 = 0x4d47f6;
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
 0x4d47f6 => {
  { let v: u32 = 0x4dc030u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4800(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4800); }
 let mut pc: u32 = 0x4d4800;
 loop { match pc {
 0x4d4800 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049d760(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4808(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4808); }
 let mut pc: u32 = 0x4d4808;
 loop { match pc {
 0x4d4808 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x170u32); cpu.ecx = v; }
  f_0049a160(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4816(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4816); }
 let mut pc: u32 = 0x4d4816;
 loop { match pc {
 0x4d4816 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d481f); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4821(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4821); }
 let mut pc: u32 = 0x4d4821;
 loop { match pc {
 0x4d4821 => {
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4829(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4829); }
 let mut pc: u32 = 0x4d4829;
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
 0x4d4829 => {
  { let v: u32 = 0x4dc060u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4840(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4840); }
 let mut pc: u32 = 0x4d4840;
 loop { match pc {
 0x4d4840 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d4849); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d484b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d484b); }
 let mut pc: u32 = 0x4d484b;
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
 0x4d484b => {
  { let v: u32 = 0x4dc0a0u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4860(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4860); }
 let mut pc: u32 = 0x4d4860;
 loop { match pc {
 0x4d4860 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d4869); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d486b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d486b); }
 let mut pc: u32 = 0x4d486b;
 loop { match pc {
 0x4d486b => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d4874); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4876(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4876); }
 let mut pc: u32 = 0x4d4876;
 loop { match pc {
 0x4d4876 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d487f); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4881(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4881); }
 let mut pc: u32 = 0x4d4881;
 loop { match pc {
 0x4d4881 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d488a); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d488c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d488c); }
 let mut pc: u32 = 0x4d488c;
 loop { match pc {
 0x4d488c => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d4895); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d4897(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d4897); }
 let mut pc: u32 = 0x4d4897;
 loop { match pc {
 0x4d4897 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d48a0); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d48a2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d48a2); }
 let mut pc: u32 = 0x4d48a2;
 loop { match pc {
 0x4d48a2 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d48ab); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d48ad(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d48ad); }
 let mut pc: u32 = 0x4d48ad;
 loop { match pc {
 0x4d48ad => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d48b6); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d48b8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d48b8); }
 let mut pc: u32 = 0x4d48b8;
 loop { match pc {
 0x4d48b8 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d48c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d48c0); }
 let mut pc: u32 = 0x4d48c0;
 loop { match pc {
 0x4d48c0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d48c9); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d48cb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d48cb); }
 let mut pc: u32 = 0x4d48cb;
 loop { match pc {
 0x4d48cb => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d48d3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d48d3); }
 let mut pc: u32 = 0x4d48d3;
 loop { match pc {
 0x4d48d3 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d48dc); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d48de(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d48de); }
 let mut pc: u32 = 0x4d48de;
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
 0x4d48de => {
  { let v: u32 = 0x4dc0c8u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d48f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d48f0); }
 let mut pc: u32 = 0x4d48f0;
 loop { match pc {
 0x4d48f0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d48f9); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d48fb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d48fb); }
 let mut pc: u32 = 0x4d48fb;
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
 0x4d48fb => {
  { let v: u32 = 0x4dc148u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00402823(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x402823); }
 let mut pc: u32 = 0x402823;
 loop { match pc {
 0x402654 => {
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x40298f; continue; }
  pc = 0x402665; continue;
 }
 0x402665 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x40266d; continue; }
  pc = 0x402669; continue;
 }
 0x402669 => {
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x40267c; continue; }
  pc = 0x40266d; continue;
 }
 0x40266d => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x402679); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x40267c; continue;
 }
 0x40267c => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = 0x9u8; cpu.w8(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax).wrapping_add(cpu.edi.wrapping_mul(4))); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4026a6; continue; }
  pc = 0x402691; continue;
 }
 0x402691 => {
  { let v: u32 = 0xffffffa4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = 0x4d74b8u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x4df304u32; cpu.w32(0xffffffa4u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x4026a6); f_004c204b(cpu);
  pc = 0x4026a6; continue;
 }
 0x4026a6 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4026c2; continue; }
  pc = 0x4026ad; continue;
 }
 0x4026ad => {
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = 0x4d74b8u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x4df2f0u32; cpu.w32(0xffffffc8u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x4026c2); f_004c204b(cpu);
  pc = 0x4026c2; continue;
 }
 0x4026c2 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4026de; continue; }
  pc = 0x4026c9; continue;
 }
 0x4026c9 => {
  { let v: u32 = 0xffffffa8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x4d74b8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x4df2dcu32; cpu.w32(0xffffffa8u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x4026de); f_004c204b(cpu);
  pc = 0x4026de; continue;
 }
 0x4026de => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4026eb; continue; }
  pc = 0x4026e4; continue;
 }
 0x4026e4 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x402700; continue; }
  pc = 0x4026eb; continue;
 }
 0x4026eb => {
  { let v: u32 = 0xffffffc0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = 0x4d74b8u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x4df2d4u32; cpu.w32(0xffffffc0u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x402700); f_004c204b(cpu);
  pc = 0x402700; continue;
 }
 0x402700 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x40271c; continue; }
  pc = 0x402707; continue;
 }
 0x402707 => {
  { let v: u32 = 0xffffffa0u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = 0x4d74b8u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x4df2c8u32; cpu.w32(0xffffffa0u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x40271c); f_004c204b(cpu);
  pc = 0x40271c; continue;
 }
 0x40271c => {
  { let v: u32 = 0x1u32; cpu.ebx = v; }
  pc = 0x402721; continue;
 }
 0x402721 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x40297a; continue; }
  pc = 0x40272c; continue;
 }
 0x40272c => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x402734; continue; }
  pc = 0x402730; continue;
 }
 0x402730 => {
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x402743; continue; }
  pc = 0x402734; continue;
 }
 0x402734 => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x402740); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x402743; continue;
 }
 0x402743 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u8 = 0xau8; cpu.w8(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(4))); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x40276d; continue; }
  pc = 0x402758; continue;
 }
 0x402758 => {
  { let v: u32 = 0xffffffd4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = 0x4d74b8u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x4df2b8u32; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x40276d); f_004c204b(cpu);
  pc = 0x40276d; continue;
 }
 0x40276d => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40280e; continue; }
  pc = 0x402778; continue;
 }
 0x402778 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40280e; continue; }
  pc = 0x402783; continue;
 }
 0x402783 => {
  { let v: u32 = cpu.r32(0xccu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x402794; continue; }
  pc = 0x40278d; continue;
 }
 0x40278d => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x4027a9; continue; }
  pc = 0x402794; continue;
 }
 0x402794 => {
  { let v: u32 = 0xffffff98u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = 0x4d74b8u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x4df2acu32; cpu.w32(0xffffff98u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x4027a9); f_004c204b(cpu);
  pc = 0x4027a9; continue;
 }
 0x4027a9 => {
  { let v: u32 = cpu.r32(0x84u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4027ba; continue; }
  pc = 0x4027b3; continue;
 }
 0x4027b3 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x4027de; continue; }
  pc = 0x4027ba; continue;
 }
 0x4027ba => {
  { let v: u32 = cpu.r32(0xccu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x84u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  cpu.push(0x4027d2); f_004053c0(cpu);
  { let v: u32 = cpu.r32(0xccu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x84u32.wrapping_add(cpu.esi), v); }
  pc = 0x4027de; continue;
 }
 0x4027de => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x4027ec; continue; }
  pc = 0x4027e5; continue;
 }
 0x4027e5 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x402801; continue; }
  pc = 0x4027ec; continue;
 }
 0x4027ec => {
  { let v: u32 = 0xffffffb0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = 0x4d74b8u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x4df2d4u32; cpu.w32(0xffffffb0u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x402801); f_004c204b(cpu);
  pc = 0x402801; continue;
 }
 0x402801 => {
  { let v: u32 = 0x9u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x402721; continue;
 }
 0x40280e => {
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = 0x4d74b8u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x4df294u32; cpu.w32(0xffffffd0u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x402823); f_004c204b(cpu);
  pc = 0x402823; continue;
 }
 0x402823 => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0xffffffccu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x8u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df28cu32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x402838); f_00407270(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = 0x4df288u32; cpu.push(v); }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u8 = 0xcu8; cpu.w8(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x40284e); f_00407100(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffff94u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u8 = 0xdu8; cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x402864); f_00407100(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = 0xeu8; cpu.w8(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  cpu.push(0x40287e); f_004053c0(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.ecx, cpu.esi); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x402897; continue; }
  pc = 0x40288f; continue;
 }
 0x40288f => {
  cpu.push(0x402894); f_004053c0(cpu);
  { let v: u32 = cpu.esi; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x402897; continue;
 }
 0x402897 => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u8 = 0xcu8; cpu.w8(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.ecx, cpu.esi); }
  if cpu.zf { pc = 0x4028aa; continue; }
  pc = 0x4028a2; continue;
 }
 0x4028a2 => {
  cpu.push(0x4028a7); f_004053c0(cpu);
  { let v: u32 = cpu.esi; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4028aa; continue;
 }
 0x4028aa => {
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u8 = 0xbu8; cpu.w8(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.ecx, cpu.esi); }
  if cpu.zf { pc = 0x4028ba; continue; }
  pc = 0x4028b5; continue;
 }
 0x4028b5 => {
  cpu.push(0x4028ba); f_004053c0(cpu);
  pc = 0x4028ba; continue;
 }
 0x4028ba => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0xffffffc4u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = 0x4d74c8u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffc4u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x4028d0); f_004c204b(cpu);
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0xffffffd8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df280u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x4028e2); f_00407270(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = 0x4df288u32; cpu.push(v); }
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u8 = 0x10u8; cpu.w8(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x4028f8); f_00407100(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffff90u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u8 = 0x11u8; cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x40290e); f_00407100(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = 0x12u8; cpu.w8(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  cpu.push(0x402928); f_004053c0(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.ecx, cpu.esi); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x402941; continue; }
  pc = 0x402939; continue;
 }
 0x402939 => {
  cpu.push(0x40293e); f_004053c0(cpu);
  { let v: u32 = cpu.esi; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x402941; continue;
 }
 0x402941 => {
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u8 = 0x10u8; cpu.w8(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.ecx, cpu.esi); }
  if cpu.zf { pc = 0x402954; continue; }
  pc = 0x40294c; continue;
 }
 0x40294c => {
  cpu.push(0x402951); f_004053c0(cpu);
  { let v: u32 = cpu.esi; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x402954; continue;
 }
 0x402954 => {
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u8 = 0xfu8; cpu.w8(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.ecx, cpu.esi); }
  if cpu.zf { pc = 0x402964; continue; }
  pc = 0x40295f; continue;
 }
 0x40295f => {
  cpu.push(0x402964); f_004053c0(cpu);
  pc = 0x402964; continue;
 }
 0x402964 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0xffffffb4u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = 0x4d74c8u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffb4u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x40297a); f_004c204b(cpu);
  pc = 0x40297a; continue;
 }
 0x40297a => {
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x8u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x402654; continue;
 }
 0x40298f => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { cpu.sub32(cpu.ecx, cpu.esi); }
  { let v: u8 = 0x7u8; cpu.w8(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x4029a1; continue; }
  pc = 0x40299c; continue;
 }
 0x40299c => {
  cpu.push(0x4029a1); f_004053c0(cpu);
  pc = 0x4029a1; continue;
 }
 0x4029a1 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.ecx, cpu.esi); }
  if cpu.zf { pc = 0x4029b3; continue; }
  pc = 0x4029ab; continue;
 }
 0x4029ab => {
  cpu.push(0x4029b0); f_004053c0(cpu);
  { let v: u32 = cpu.esi; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4029b3; continue;
 }
 0x4029b3 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.ecx, cpu.esi); }
  if cpu.zf { pc = 0x4029c6; continue; }
  pc = 0x4029c1; continue;
 }
 0x4029c1 => {
  cpu.push(0x4029c6); f_004053c0(cpu);
  pc = 0x4029c6; continue;
 }
 0x4029c6 => {
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004028d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4028d0); }
 let mut pc: u32 = 0x4028d0;
 loop { match pc {
 0x402654 => {
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x40298f; continue; }
  pc = 0x402665; continue;
 }
 0x402665 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x40266d; continue; }
  pc = 0x402669; continue;
 }
 0x402669 => {
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x40267c; continue; }
  pc = 0x40266d; continue;
 }
 0x40266d => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x402679); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x40267c; continue;
 }
 0x40267c => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = 0x9u8; cpu.w8(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax).wrapping_add(cpu.edi.wrapping_mul(4))); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4026a6; continue; }
  pc = 0x402691; continue;
 }
 0x402691 => {
  { let v: u32 = 0xffffffa4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = 0x4d74b8u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x4df304u32; cpu.w32(0xffffffa4u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x4026a6); f_004c204b(cpu);
  pc = 0x4026a6; continue;
 }
 0x4026a6 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4026c2; continue; }
  pc = 0x4026ad; continue;
 }
 0x4026ad => {
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = 0x4d74b8u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x4df2f0u32; cpu.w32(0xffffffc8u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x4026c2); f_004c204b(cpu);
  pc = 0x4026c2; continue;
 }
 0x4026c2 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4026de; continue; }
  pc = 0x4026c9; continue;
 }
 0x4026c9 => {
  { let v: u32 = 0xffffffa8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x4d74b8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x4df2dcu32; cpu.w32(0xffffffa8u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x4026de); f_004c204b(cpu);
  pc = 0x4026de; continue;
 }
 0x4026de => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4026eb; continue; }
  pc = 0x4026e4; continue;
 }
 0x4026e4 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x402700; continue; }
  pc = 0x4026eb; continue;
 }
 0x4026eb => {
  { let v: u32 = 0xffffffc0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = 0x4d74b8u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x4df2d4u32; cpu.w32(0xffffffc0u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x402700); f_004c204b(cpu);
  pc = 0x402700; continue;
 }
 0x402700 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x40271c; continue; }
  pc = 0x402707; continue;
 }
 0x402707 => {
  { let v: u32 = 0xffffffa0u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = 0x4d74b8u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x4df2c8u32; cpu.w32(0xffffffa0u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x40271c); f_004c204b(cpu);
  pc = 0x40271c; continue;
 }
 0x40271c => {
  { let v: u32 = 0x1u32; cpu.ebx = v; }
  pc = 0x402721; continue;
 }
 0x402721 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x40297a; continue; }
  pc = 0x40272c; continue;
 }
 0x40272c => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x402734; continue; }
  pc = 0x402730; continue;
 }
 0x402730 => {
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x402743; continue; }
  pc = 0x402734; continue;
 }
 0x402734 => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x402740); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x402743; continue;
 }
 0x402743 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u8 = 0xau8; cpu.w8(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(4))); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x40276d; continue; }
  pc = 0x402758; continue;
 }
 0x402758 => {
  { let v: u32 = 0xffffffd4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = 0x4d74b8u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x4df2b8u32; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x40276d); f_004c204b(cpu);
  pc = 0x40276d; continue;
 }
 0x40276d => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40280e; continue; }
  pc = 0x402778; continue;
 }
 0x402778 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40280e; continue; }
  pc = 0x402783; continue;
 }
 0x402783 => {
  { let v: u32 = cpu.r32(0xccu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x402794; continue; }
  pc = 0x40278d; continue;
 }
 0x40278d => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x4027a9; continue; }
  pc = 0x402794; continue;
 }
 0x402794 => {
  { let v: u32 = 0xffffff98u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = 0x4d74b8u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x4df2acu32; cpu.w32(0xffffff98u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x4027a9); f_004c204b(cpu);
  pc = 0x4027a9; continue;
 }
 0x4027a9 => {
  { let v: u32 = cpu.r32(0x84u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4027ba; continue; }
  pc = 0x4027b3; continue;
 }
 0x4027b3 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x4027de; continue; }
  pc = 0x4027ba; continue;
 }
 0x4027ba => {
  { let v: u32 = cpu.r32(0xccu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x84u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  cpu.push(0x4027d2); f_004053c0(cpu);
  { let v: u32 = cpu.r32(0xccu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x84u32.wrapping_add(cpu.esi), v); }
  pc = 0x4027de; continue;
 }
 0x4027de => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x4027ec; continue; }
  pc = 0x4027e5; continue;
 }
 0x4027e5 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x402801; continue; }
  pc = 0x4027ec; continue;
 }
 0x4027ec => {
  { let v: u32 = 0xffffffb0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = 0x4d74b8u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x4df2d4u32; cpu.w32(0xffffffb0u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x402801); f_004c204b(cpu);
  pc = 0x402801; continue;
 }
 0x402801 => {
  { let v: u32 = 0x9u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x402721; continue;
 }
 0x40280e => {
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = 0x4d74b8u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x4df294u32; cpu.w32(0xffffffd0u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x402823); f_004c204b(cpu);
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0xffffffccu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x8u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df28cu32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x402838); f_00407270(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = 0x4df288u32; cpu.push(v); }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u8 = 0xcu8; cpu.w8(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x40284e); f_00407100(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffff94u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u8 = 0xdu8; cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x402864); f_00407100(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = 0xeu8; cpu.w8(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  cpu.push(0x40287e); f_004053c0(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.ecx, cpu.esi); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x402897; continue; }
  pc = 0x40288f; continue;
 }
 0x40288f => {
  cpu.push(0x402894); f_004053c0(cpu);
  { let v: u32 = cpu.esi; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x402897; continue;
 }
 0x402897 => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u8 = 0xcu8; cpu.w8(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.ecx, cpu.esi); }
  if cpu.zf { pc = 0x4028aa; continue; }
  pc = 0x4028a2; continue;
 }
 0x4028a2 => {
  cpu.push(0x4028a7); f_004053c0(cpu);
  { let v: u32 = cpu.esi; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4028aa; continue;
 }
 0x4028aa => {
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u8 = 0xbu8; cpu.w8(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.ecx, cpu.esi); }
  if cpu.zf { pc = 0x4028ba; continue; }
  pc = 0x4028b5; continue;
 }
 0x4028b5 => {
  cpu.push(0x4028ba); f_004053c0(cpu);
  pc = 0x4028ba; continue;
 }
 0x4028ba => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0xffffffc4u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = 0x4d74c8u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffc4u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x4028d0); f_004c204b(cpu);
  pc = 0x4028d0; continue;
 }
 0x4028d0 => {
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0xffffffd8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df280u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x4028e2); f_00407270(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = 0x4df288u32; cpu.push(v); }
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u8 = 0x10u8; cpu.w8(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x4028f8); f_00407100(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffff90u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u8 = 0x11u8; cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x40290e); f_00407100(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = 0x12u8; cpu.w8(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  cpu.push(0x402928); f_004053c0(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.ecx, cpu.esi); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x402941; continue; }
  pc = 0x402939; continue;
 }
 0x402939 => {
  cpu.push(0x40293e); f_004053c0(cpu);
  { let v: u32 = cpu.esi; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x402941; continue;
 }
 0x402941 => {
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u8 = 0x10u8; cpu.w8(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.ecx, cpu.esi); }
  if cpu.zf { pc = 0x402954; continue; }
  pc = 0x40294c; continue;
 }
 0x40294c => {
  cpu.push(0x402951); f_004053c0(cpu);
  { let v: u32 = cpu.esi; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x402954; continue;
 }
 0x402954 => {
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u8 = 0xfu8; cpu.w8(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.ecx, cpu.esi); }
  if cpu.zf { pc = 0x402964; continue; }
  pc = 0x40295f; continue;
 }
 0x40295f => {
  cpu.push(0x402964); f_004053c0(cpu);
  pc = 0x402964; continue;
 }
 0x402964 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0xffffffb4u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = 0x4d74c8u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffb4u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x40297a); f_004c204b(cpu);
  pc = 0x40297a; continue;
 }
 0x40297a => {
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x8u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x402654; continue;
 }
 0x40298f => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { cpu.sub32(cpu.ecx, cpu.esi); }
  { let v: u8 = 0x7u8; cpu.w8(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x4029a1; continue; }
  pc = 0x40299c; continue;
 }
 0x40299c => {
  cpu.push(0x4029a1); f_004053c0(cpu);
  pc = 0x4029a1; continue;
 }
 0x4029a1 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.ecx, cpu.esi); }
  if cpu.zf { pc = 0x4029b3; continue; }
  pc = 0x4029ab; continue;
 }
 0x4029ab => {
  cpu.push(0x4029b0); f_004053c0(cpu);
  { let v: u32 = cpu.esi; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4029b3; continue;
 }
 0x4029b3 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.ecx, cpu.esi); }
  if cpu.zf { pc = 0x4029c6; continue; }
  pc = 0x4029c1; continue;
 }
 0x4029c1 => {
  cpu.push(0x4029c6); f_004053c0(cpu);
  pc = 0x4029c6; continue;
 }
 0x4029c6 => {
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004029f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4029f0); }
 let mut pc: u32 = 0x4029f0;
 loop { match pc {
 0x4029f0 => {
  { let v: u32 = cpu.r32(0xffffff9cu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x4df244u32; cpu.push(v); }
  cpu.push(0x4029fe); f_0042d110(cpu);
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  cpu.push(0x402a0c); f_00402d30(cpu);
  { let v: u32 = 0x402a12u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040e0b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40e0b0); }
 let mut pc: u32 = 0x40e0b0;
 loop { match pc {
 0x40e0b0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x501150u32); cpu.ecx = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d117bu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x44u32); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x40e1a2; continue; }
  pc = 0x40e0da; continue;
 }
 0x40e0da => {
  pc = cpu.r32(0x40e33cu32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x40e0e1 => {
  { let v = 0x4dfb4cu32; cpu.push(v); }
  cpu.push(0x40e0eb); f_004414c0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0xbb8u32; cpu.eax = v; }
  pc = 0x40e1a2; continue;
 }
 0x40e0f8 => {
  { let v: u32 = 0x3fc00000u32; cpu.w32(0x501154u32, v); }
  { let v: u32 = 0x3f800000u32; cpu.w32(0x501164u32, v); }
  { let v: u32 = 0x0u32; cpu.w32(0x501160u32, v); }
  pc = 0x40e17b; continue;
 }
 0x40e118 => {
  { let v: u32 = cpu.r32(0x500d44u32); cpu.ecx = v; }
  { let v: u32 = 0x3fc00000u32; cpu.w32(0x501154u32, v); }
  { let v: u32 = 0x3f800000u32; cpu.w32(0x501164u32, v); }
  { let v: u32 = 0x3f800000u32; cpu.w32(0x501160u32, v); }
  { let v: u32 = 0xbb8u32; cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x501158u32, v); }
  { let v: u32 = 0x0u32; cpu.w32(0x50115cu32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x501168u32, v); }
  pc = 0x40e1a2; continue;
 }
 0x40e15d => {
  { let v: u32 = 0x3fc00000u32; cpu.w32(0x501154u32, v); }
  { let v: u32 = 0x0u32; cpu.w32(0x501164u32, v); }
  { let v: u32 = 0x3f800000u32; cpu.w32(0x501160u32, v); }
  pc = 0x40e17b; continue;
 }
 0x40e17b => {
  { let v = (cpu.r32(0xb06208u32) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x500d44u32); cpu.edx = v; }
  { let v: u32 = 0x3e8u32; cpu.eax = v; }
  { let v: u32 = 0x447a0000u32; cpu.w32(0x501158u32, v); }
  { let v = cpu.st(0); cpu.wf32(0x50115cu32, v); cpu.fpop(); }
  pc = 0x40e19c; continue;
 }
 0x40e19c => {
  { let v: u32 = cpu.edx; cpu.w32(0x501168u32, v); }
  pc = 0x40e1a2; continue;
 }
 0x40e1a2 => {
  { let v: u32 = cpu.r32(0x501150u32); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4dfb38u32; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v = 0x40u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x501150u32, v); }
  cpu.push(0x40e1c1); f_0043de20(cpu);
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x40e1cb); f_0042c460(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x50u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x40e1dd => {
  { let v: u32 = 0x3fc00000u32; cpu.w32(0x501154u32, v); }
  { let v: u32 = 0x3f800000u32; cpu.w32(0x501164u32, v); }
  { let v: u32 = 0x0u32; cpu.w32(0x501160u32, v); }
  pc = 0x40e25d; continue;
 }
 0x40e1fd => {
  { let v: u32 = cpu.r32(0x500d48u32); cpu.edx = v; }
  { let v: u32 = 0x3fc00000u32; cpu.w32(0x501154u32, v); }
  { let v: u32 = 0x3f800000u32; cpu.w32(0x501164u32, v); }
  { let v: u32 = 0x3f800000u32; cpu.w32(0x501160u32, v); }
  { let v: u32 = 0xbb8u32; cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x501158u32, v); }
  { let v: u32 = 0x0u32; cpu.w32(0x50115cu32, v); }
  pc = 0x40e19c; continue;
 }
 0x40e23f => {
  { let v: u32 = 0x3fc00000u32; cpu.w32(0x501154u32, v); }
  { let v: u32 = 0x0u32; cpu.w32(0x501164u32, v); }
  { let v: u32 = 0x3f800000u32; cpu.w32(0x501160u32, v); }
  pc = 0x40e25d; continue;
 }
 0x40e25d => {
  { let v = (cpu.r32(0xb06208u32) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x500d48u32); cpu.ecx = v; }
  { let v: u32 = 0x3e8u32; cpu.eax = v; }
  { let v: u32 = 0x447a0000u32; cpu.w32(0x501158u32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x501168u32, v); }
  { let v = cpu.st(0); cpu.wf32(0x50115cu32, v); cpu.fpop(); }
  pc = 0x40e1a2; continue;
 }
 0x40e289 => {
  { let v: u32 = cpu.r32(0x4df7bcu32); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x40e295); f_0040b7c0(cpu);
  { let v: u32 = cpu.r32(0xb06160u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0x8u32); }
  if (cpu.sf == cpu.of) { pc = 0x40e2f0; continue; }
  pc = 0x40e2a2; continue;
 }
 0x40e2a2 => {
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x40e2a9); f_004341e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x0u32; cpu.w32(0x4cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x40e2ca; continue; }
  pc = 0x40e2bc; continue;
 }
 0x40e2bc => {
  { let v = 0x9b1d08u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x40e2c8); f_00435a20(cpu);
  pc = 0x40e2cc; continue;
 }
 0x40e2ca => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x40e2cc; continue;
 }
 0x40e2cc => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v = 0x4df94cu32; cpu.push(v); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x58u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x40e2e6); f_00405840(cpu);
  { let v: u32 = 0x9b2510u32; cpu.ecx = v; }
  cpu.push(0x40e2f0); f_004a2c60(cpu);
  pc = 0x40e2f0; continue;
 }
 0x40e2f0 => {
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x501164u32, v); }
  { let v: u32 = 0x0u32; cpu.w32(0x501160u32, v); }
  { let v: u32 = 0x0u32; cpu.w32(0x501158u32, v); }
  { let v: u32 = 0x0u32; cpu.w32(0x50115cu32, v); }
  { let v: u32 = 0x0u32; cpu.w32(0x501168u32, v); }
  { let v: u32 = 0x0u32; cpu.w32(0x501150u32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x50u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00416570(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x416570); }
 let mut pc: u32 = 0x416570;
 loop { match pc {
 0x416570 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x3u32; cpu.w32(0x174u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x4d5570u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x9b2168u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x178u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x1f4u32; cpu.w32(0x17cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00416e6f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x416e6f); }
 let mut pc: u32 = 0x416e6f;
 loop { match pc {
 0x416e6f => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x416e77); f_004c2140(cpu);
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x416f5d; continue;
 }
 0x416f5d => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041726f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41726f); }
 let mut pc: u32 = 0x41726f;
 loop { match pc {
 0x417253 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x41725c); f_00441c70(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x417273; continue; }
  pc = 0x417264; continue;
 }
 0x417264 => {
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if (cpu.sf != cpu.of) { pc = 0x417273; continue; }
  pc = 0x417268; continue;
 }
 0x417268 => {
  { cpu.sub32(cpu.esi, cpu.r32(0xcu32.wrapping_add(cpu.eax))); }
  if (cpu.sf == cpu.of) { pc = 0x417273; continue; }
  pc = 0x41726d; continue;
 }
 0x41726d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  pc = 0x41726f; continue;
 }
 0x41726f => {
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  pc = 0x417278; continue;
 }
 0x417273 => {
  { let v: u32 = 0x500a9cu32; cpu.eax = v; }
  pc = 0x417278; continue;
 }
 0x417278 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x2fu8); }
  if cpu.zf { pc = 0x417282; continue; }
  pc = 0x41727d; continue;
 }
 0x41727d => {
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x417253; continue; }
  pc = 0x417282; continue;
 }
 0x417282 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x417296); f_00405cc0(cpu);
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x41729f); f_00405ce0(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = 0x3u8; cpu.w8(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  cpu.push(0x4172b8); f_004053c0(cpu);
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u8 = 0x2u8; cpu.w8(0x28u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x4172ee; continue; }
  pc = 0x4172cb; continue;
 }
 0x4172cb => {
  cpu.push(0x4172d0); f_004053c0(cpu);
  pc = 0x4172ee; continue;
 }
 0x4172ee => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = 0x4e0880u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x417308); f_00412e60(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x28u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x417335; continue; }
  pc = 0x417315; continue;
 }
 0x417315 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.ebx); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x417331; continue; }
  pc = 0x417326; continue;
 }
 0x417326 => {
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x417331; continue; }
  pc = 0x41732a; continue;
 }
 0x41732a => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x417331); f_00405520(cpu);
  pc = 0x417331; continue;
 }
 0x417331 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x417335; continue;
 }
 0x417335 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x28u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x417346; continue; }
  pc = 0x417341; continue;
 }
 0x417341 => {
  cpu.push(0x417346); f_004053c0(cpu);
  pc = 0x417346; continue;
 }
 0x417346 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x1cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00417370(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x417370); }
 let mut pc: u32 = 0x417370;
 loop { match pc {
 0x417370 => {
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00417380(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x417380); }
 let mut pc: u32 = 0x417380;
 loop { match pc {
 0x417380 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x4e091cu32; cpu.push(v); }
  let t = cpu.r32(0x9b21f4u32); cpu.push(0x417397); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x4173a1); f_00414200(cpu);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041de70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41de70); }
 let mut pc: u32 = 0x41de70;
 loop { match pc {
 0x41de70 => {
  { let v = (cpu.r32(0xb1293cu32) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = 0x1u32; cpu.w32(0xc9ca00u32, v); }
  { let v = cpu.st(0) * cpu.rf64(0x4d5698u32); cpu.set_st(0, v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0xb18a08u32, v); cpu.fpop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00424154(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x424154); }
 let mut pc: u32 = 0x424154;
 loop { match pc {
 0x40af50 => {
  { let v: u32 = cpu.r32(0xb06208u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x44u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0xc987f0u32); cpu.push(0x40af63); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  cpu.push(0x40af6b); f_0040ccd0(cpu);
  { cpu.and8(cpu.r8(0xb129ecu32), 0x1u8); }
  if cpu.zf { pc = 0x40af79; continue; }
  pc = 0x40af74; continue;
 }
 0x40af74 => {
  cpu.push(0x40af79); f_00408470(cpu);
  pc = 0x40af79; continue;
 }
 0x40af79 => {
  { let v: u32 = 0x9b0e50u32; cpu.ecx = v; }
  cpu.push(0x40af83); f_004986e0(cpu);
  { let v: u32 = cpu.r32(0xb0616cu32); cpu.eax = v; }
  { let v: u32 = 0x8u32; cpu.edi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40b08c; continue; }
  pc = 0x40af95; continue;
 }
 0x40af95 => {
  { cpu.sub32(cpu.r32(0xb06160u32), cpu.edi); }
  if !cpu.zf { pc = 0x40b08c; continue; }
  pc = 0x40afa1; continue;
 }
 0x40afa1 => {
  { let v: u32 = cpu.r32(0x501178u32); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x40afae); f_0049e7a0(cpu);
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = 0x3f800000u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x9b0e50u32; cpu.ecx = v; }
  cpu.push(0x40afc2); f_0049eb00(cpu);
  { let v: u32 = cpu.r32(0x501178u32); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40afce); f_0049ef30(cpu);
  { let v: u32 = cpu.r32(0x4df7b8u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40b5e2; continue; }
  pc = 0x40afdb; continue;
 }
 0x40afdb => {
  { let v: u32 = cpu.r32(0x501178u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x17cu32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x40b5e2; continue; }
  pc = 0x40afef; continue;
 }
 0x40afef => {
  { let v: u32 = cpu.r32(0xb12a44u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x40b020; continue; }
  pc = 0x40aff8; continue;
 }
 0x40aff8 => {
  { let v: u32 = cpu.r32(0x501184u32); cpu.ecx = v; }
  cpu.push(0x40b003); f_004a3ed0(cpu);
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = 0x3f800000u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x9b0e50u32; cpu.ecx = v; }
  cpu.push(0x40b017); f_0049eb00(cpu);
  { let v: u32 = cpu.r32(0x501184u32); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x40b046; continue;
 }
 0x40b020 => {
  { let v: u32 = cpu.r32(0x501180u32); cpu.ecx = v; }
  cpu.push(0x40b02b); f_004a3ed0(cpu);
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = 0x3f800000u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x9b0e50u32; cpu.ecx = v; }
  cpu.push(0x40b03f); f_0049eb00(cpu);
  { let v: u32 = cpu.r32(0x501180u32); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x40b046; continue;
 }
 0x40b046 => {
  cpu.push(0x40b04b); f_004a4300(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x40b052); f_0049ef30(cpu);
  { let v: u32 = cpu.r32(0x501188u32); cpu.ecx = v; }
  cpu.push(0x40b05d); f_004a3ed0(cpu);
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = 0x3f800000u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x9b0e50u32; cpu.ecx = v; }
  cpu.push(0x40b071); f_0049eb00(cpu);
  { let v: u32 = cpu.r32(0x501188u32); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40b07d); f_004a4300(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x40b084); f_0049ef30(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x44u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x40b08c => {
  { let v: u32 = cpu.r32(0x501170u32); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x40b0cf; continue; }
  pc = 0x40b096; continue;
 }
 0x40b096 => {
  { let v: u32 = cpu.r32(0x500c18u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x40b0b0; continue; }
  pc = 0x40b0a2; continue;
 }
 0x40b0a2 => {
  { let v: u32 = cpu.r32(0x501174u32); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x40b0cf; continue; }
  pc = 0x40b0ac; continue;
 }
 0x40b0ac => {
  { let v = 0x0u32; cpu.push(v); }
  pc = 0x40b0ca; continue;
 }
 0x40b0b0 => {
  { let v: u32 = cpu.r32(0x501174u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40b0cf; continue; }
  pc = 0x40b0b9; continue;
 }
 0x40b0b9 => {
  cpu.push(0x40b0be); f_0049e7d0(cpu);
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  { let v: u8 = (cpu.zf) as u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x501174u32); cpu.ecx = v; }
  pc = 0x40b0ca; continue;
 }
 0x40b0ca => {
  cpu.push(0x40b0cf); f_00416d90(cpu);
  pc = 0x40b0cf; continue;
 }
 0x40b0cf => {
  { let v: u32 = 0x9b2510u32; cpu.ecx = v; }
  cpu.push(0x40b0d9); f_004a2c40(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x40b12d; continue; }
  pc = 0x40b0df; continue;
 }
 0x40b0df => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40b12d; continue; }
  pc = 0x40b0e6; continue;
 }
 0x40b0e6 => {
  { let v: u32 = cpu.r32(0x501194u32); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x501150u32, v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x40b28e; continue; }
  pc = 0x40b0fd; continue;
 }
 0x40b0fd => {
  { let v: u32 = cpu.r32(0xad6c80u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x40b11e; continue; }
  pc = 0x40b10a; continue;
 }
 0x40b10a => {
  cpu.push(0x40b10f); f_0042e060(cpu);
  { let v: u32 = 0x1u32; cpu.w32(0x501194u32, v); }
  pc = 0x40b28e; continue;
 }
 0x40b11e => {
  { let v: u32 = 0x2u32; cpu.w32(0x501194u32, v); }
  pc = 0x40b28e; continue;
 }
 0x40b12d => {
  { let v: u32 = cpu.r32(0x501190u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40b22d; continue; }
  pc = 0x40b13a; continue;
 }
 0x40b13a => {
  { let v: u32 = cpu.r32(0x501178u32); cpu.ecx = v; }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x40b147); f_0049e7a0(cpu);
  cpu.push(0x40b14c); f_0040acd0(cpu);
  { let v: u32 = cpu.r32(0x500d40u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40b29b; continue; }
  pc = 0x40b159; continue;
 }
 0x40b159 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x40b29b; continue; }
  pc = 0x40b164; continue;
 }
 0x40b164 => {
  { let v: u32 = cpu.r32(0x501178u32); cpu.ecx = v; }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40b174); f_0049eb00(cpu);
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x501178u32); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x40b18d); f_0049eb00(cpu);
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x500d40u32); cpu.edx = v; }
  { let v = cpu.st(0) + cpu.rf32(0x4u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x1cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  let t = cpu.r32(0xc98800u32); cpu.push(0x40b1a7); cpu.call(t);
  { let v: u32 = cpu.r32(0x500d40u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x18u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x1cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  let t = cpu.r32(0xc98804u32); cpu.push(0x40b1c3); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v = 0x4eb378u32; cpu.push(v); }
  { let v = (cpu.r32(0x1cu32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf32(0x1cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  let t = cpu.r32(0xc98788u32); cpu.push(0x40b1da); cpu.call(t);
  { let v: u32 = cpu.r32(0x500d40u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.st(0) - cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x3f800000u32; cpu.push(v); }
  { let v = 0x3f800000u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4d53dcu32); cpu.set_st(0, v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x3cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x34u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4d53dcu32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  let t = cpu.r32(0xc98790u32); cpu.push(0x40b228); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x24u32); cpu.esp = v; }
  pc = 0x40b29b; continue;
 }
 0x40b22d => {
  { let v: u32 = cpu.r32(0xb06160u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if (cpu.sf == cpu.of) { pc = 0x40b24f; continue; }
  pc = 0x40b236; continue;
 }
 0x40b236 => {
  { let v: u32 = cpu.r32(0x501178u32); cpu.ecx = v; }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x40b243); f_0049e7a0(cpu);
  cpu.push(0x40b248); f_0040acd0(cpu);
  cpu.push(0x40b24d); f_0040ad90(cpu);
  pc = 0x40b29b; continue;
 }
 0x40b24f => {
  if !cpu.zf { pc = 0x40b289; continue; }
  pc = 0x40b251; continue;
 }
 0x40b251 => {
  { let v: u32 = cpu.r32(0x501194u32); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x501150u32, v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40b285; continue; }
  pc = 0x40b264; continue;
 }
 0x40b264 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x40b27b; continue; }
  pc = 0x40b269; continue;
 }
 0x40b269 => {
  { let v: u32 = cpu.r32(0xad6c80u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40b27b; continue; }
  pc = 0x40b276; continue;
 }
 0x40b276 => {
  cpu.push(0x40b27b); f_0042e060(cpu);
  pc = 0x40b27b; continue;
 }
 0x40b27b => {
  { let v: u32 = 0x0u32; cpu.w32(0x501194u32, v); }
  pc = 0x40b285; continue;
 }
 0x40b285 => {
  { let v = 0x1u32; cpu.push(v); }
  pc = 0x40b290; continue;
 }
 0x40b289 => {
  cpu.push(0x40b28e); f_0040acd0(cpu);
  pc = 0x40b28e; continue;
 }
 0x40b28e => {
  { let v = 0x0u32; cpu.push(v); }
  pc = 0x40b290; continue;
 }
 0x40b290 => {
  { let v: u32 = cpu.r32(0x501178u32); cpu.ecx = v; }
  cpu.push(0x40b29b); f_0049e7a0(cpu);
  pc = 0x40b29b; continue;
 }
 0x40b29b => {
  { let v: u32 = cpu.r32(0x4df7b8u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40b59c; continue; }
  pc = 0x40b2a8; continue;
 }
 0x40b2a8 => {
  { cpu.sub32(cpu.r32(0xb06160u32), cpu.edi); }
  if !cpu.zf { pc = 0x40b59c; continue; }
  pc = 0x40b2b4; continue;
 }
 0x40b2b4 => {
  { let v: u32 = cpu.r32(0x501178u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x17cu32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x40b59c; continue; }
  pc = 0x40b2c8; continue;
 }
 0x40b2c8 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x40b2d7; continue; }
  pc = 0x40b2cc; continue;
 }
 0x40b2cc => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x40b59c; continue; }
  pc = 0x40b2d7; continue;
 }
 0x40b2d7 => {
  { let v: u32 = cpu.r32(0xb12a44u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x40b2fb; continue; }
  pc = 0x40b2e0; continue;
 }
 0x40b2e0 => {
  { let v: u32 = cpu.r32(0x501184u32); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x40b2ef; continue; }
  pc = 0x40b2ea; continue;
 }
 0x40b2ea => {
  cpu.push(0x40b2ef); f_004a3ed0(cpu);
  pc = 0x40b2ef; continue;
 }
 0x40b2ef => {
  { let v: u32 = cpu.r32(0x501180u32); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x40b319; continue; }
  pc = 0x40b2f9; continue;
 }
 0x40b2f9 => {
  pc = 0x40b314; continue;
 }
 0x40b2fb => {
  { let v: u32 = cpu.r32(0x501180u32); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x40b30a; continue; }
  pc = 0x40b305; continue;
 }
 0x40b305 => {
  cpu.push(0x40b30a); f_004a3ed0(cpu);
  pc = 0x40b30a; continue;
 }
 0x40b30a => {
  { let v: u32 = cpu.r32(0x501184u32); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x40b319; continue; }
  pc = 0x40b314; continue;
 }
 0x40b314 => {
  cpu.push(0x40b319); f_004a3f60(cpu);
  pc = 0x40b319; continue;
 }
 0x40b319 => {
  { let v: u32 = cpu.r32(0xb129e8u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50118cu32); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x40b546; continue; }
  pc = 0x40b32c; continue;
 }
 0x40b32c => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x40b57f; continue; }
  pc = 0x40b334; continue;
 }
 0x40b334 => {
  cpu.push(0x40b339); f_004a44a0(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x40b57f; continue; }
  pc = 0x40b341; continue;
 }
 0x40b341 => {
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x40b348); f_004341e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40b35f; continue; }
  pc = 0x40b34f; continue;
 }
 0x40b34f => {
  { let v = 0x9b24b8u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x40b35b); f_00435a20(cpu);
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  pc = 0x40b361; continue;
 }
 0x40b35f => {
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  pc = 0x40b361; continue;
 }
 0x40b361 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x40b44c; continue; }
  pc = 0x40b370; continue;
 }
 0x40b370 => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x40b377); f_004c2090(cpu);
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x40b38c; continue; }
  pc = 0x40b380; continue;
 }
 0x40b380 => {
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x40b38e; continue;
 }
 0x40b38c => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x40b38e; continue;
 }
 0x40b38e => {
  { let v: u32 = cpu.esi; cpu.w32(0x20u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.edi); }
  { let v: u32 = 0x1u32; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  if !cpu.zf { pc = 0x40b3d3; continue; }
  pc = 0x40b39e; continue;
 }
 0x40b39e => {
  { let v = 0x28u32; cpu.push(v); }
  cpu.push(0x40b3a5); f_004c2090(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x40b3cd; continue; }
  pc = 0x40b3ac; continue;
 }
 0x40b3ac => {
  { let v = 0x407ab0u32; cpu.push(v); }
  { let v = 0x4079a0u32; cpu.push(v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax); cpu.edi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x24u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x1u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x40b3c9); f_004c2140(cpu);
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x40b44c; continue;
 }
 0x40b3cd => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x40b44c; continue;
 }
 0x40b3d3 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x40b3de; continue; }
  pc = 0x40b3db; continue;
 }
 0x40b3db => {
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x40b3de; continue;
 }
 0x40b3de => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(8)); cpu.eax = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax.wrapping_mul(4)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x40b3f1); f_004c2090(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40b412; continue; }
  pc = 0x40b3f8; continue;
 }
 0x40b3f8 => {
  { let v = 0x407ab0u32; cpu.push(v); }
  { let v = 0x4079a0u32; cpu.push(v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax); cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x24u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x40b410); f_004c2140(cpu);
  pc = 0x40b414; continue;
 }
 0x40b412 => {
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  pc = 0x40b414; continue;
 }
 0x40b414 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x40b43b; continue; }
  pc = 0x40b41f; continue;
 }
 0x40b41f => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x40b421; continue;
 }
 0x40b421 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ebx.wrapping_mul(1)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  cpu.push(0x40b430); f_0040f510(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x24u32); cpu.edi = v; }
  { cpu.sub32(cpu.ebp, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x40b421; continue; }
  pc = 0x40b43b; continue;
 }
 0x40b43b => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x40b448; continue; }
  pc = 0x40b43f; continue;
 }
 0x40b43f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = 0x3u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x40b448); cpu.call(t);
  pc = 0x40b448; continue;
 }
 0x40b448 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  pc = 0x40b44c; continue;
 }
 0x40b44c => {
  { let v: u32 = 0x30u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x40b455); f_004247f0(cpu);
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x44u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x40b468); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x4d533cu32; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u16 = 0x3u16; cpu.w16(0x38u32.wrapping_add(cpu.esp), v); }
  { let v: u16 = 0x7ffbu16; cpu.w16(0x3au32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if !cpu.zf { pc = 0x40b4a8; continue; }
  pc = 0x40b49f; continue;
 }
 0x40b49f => {
  { let v = 0xau32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x40b4a8); f_00407450(cpu);
  pc = 0x40b4a8; continue;
 }
 0x40b4a8 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if !cpu.zf { pc = 0x40b4bc; continue; }
  pc = 0x40b4b2; continue;
 }
 0x40b4b2 => {
  { let v: u32 = cpu.eax.wrapping_add(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40b4bc); f_00407450(cpu);
  pc = 0x40b4bc; continue;
 }
 0x40b4bc => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = cpu.r16(0x38u32.wrapping_add(cpu.esp)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = cpu.r16(0x3au32.wrapping_add(cpu.esp)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u32 = 0x3cu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0xau32.wrapping_add(cpu.esi), v); }
  cpu.push(0x40b4ed); f_00406cc0(cpu);
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  cpu.push(0x40b50e); f_0040c380(cpu);
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x40b534; continue; }
  pc = 0x40b52b; continue;
 }
 0x40b52b => {
  cpu.push(0x40b530); f_004053c0(cpu);
  { let v: u32 = cpu.ebx; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  pc = 0x40b534; continue;
 }
 0x40b534 => {
  { let v: u32 = 0x30u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x40b53d); f_00424820(cpu);
  { let v: u32 = cpu.r32(0x50118cu32); cpu.ecx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  pc = 0x40b57a; continue;
 }
 0x40b546 => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x40b57f; continue; }
  pc = 0x40b54a; continue;
 }
 0x40b54a => {
  cpu.push(0x40b54f); f_004a44a0(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40b57f; continue; }
  pc = 0x40b553; continue;
 }
 0x40b553 => {
  { let v: u32 = cpu.r32(0x50118cu32); cpu.esi = v; }
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x40b560); f_004341e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40b575; continue; }
  pc = 0x40b567; continue;
 }
 0x40b567 => {
  { let v = 0x9b2468u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x40b573); f_00435a20(cpu);
  pc = 0x40b577; continue;
 }
 0x40b575 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x40b577; continue;
 }
 0x40b577 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  pc = 0x40b57a; continue;
 }
 0x40b57a => {
  cpu.push(0x40b57f); f_00437460(cpu);
  pc = 0x40b57f; continue;
 }
 0x40b57f => {
  { let v: u32 = cpu.r32(0x501188u32); cpu.ecx = v; }
  cpu.push(0x40b58a); f_004a3ed0(cpu);
  { let v: u32 = 0x9b0e50u32; cpu.ecx = v; }
  cpu.push(0x40b594); f_00498110(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x44u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x40b59c => {
  { let v: u32 = cpu.r32(0x501180u32); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x40b5ab; continue; }
  pc = 0x40b5a6; continue;
 }
 0x40b5a6 => {
  cpu.push(0x40b5ab); f_004a3f60(cpu);
  pc = 0x40b5ab; continue;
 }
 0x40b5ab => {
  { let v: u32 = cpu.r32(0x501184u32); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x40b5ba; continue; }
  pc = 0x40b5b5; continue;
 }
 0x40b5b5 => {
  cpu.push(0x40b5ba); f_004a3f60(cpu);
  pc = 0x40b5ba; continue;
 }
 0x40b5ba => {
  { let v: u32 = cpu.r32(0x501188u32); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x40b5c9; continue; }
  pc = 0x40b5c4; continue;
 }
 0x40b5c4 => {
  cpu.push(0x40b5c9); f_004a3f60(cpu);
  pc = 0x40b5c9; continue;
 }
 0x40b5c9 => {
  { let v: u32 = cpu.r32(0x50118cu32); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x40b5d8; continue; }
  pc = 0x40b5d3; continue;
 }
 0x40b5d3 => {
  cpu.push(0x40b5d8); f_004a3f60(cpu);
  pc = 0x40b5d8; continue;
 }
 0x40b5d8 => {
  { let v: u32 = 0x9b0e50u32; cpu.ecx = v; }
  cpu.push(0x40b5e2); f_00498110(cpu);
  pc = 0x40b5e2; continue;
 }
 0x40b5e2 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x44u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x424154 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x5041fcu32, v); }
  let t = cpu.r32(0xc987acu32); cpu.push(0x424160); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x40af50; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00430001(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x430001); }
 let mut pc: u32 = 0x430001;
 loop { match pc {
 0x430001 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00440065(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x440065); }
 let mut pc: u32 = 0x440065;
 loop { match pc {
 0x440065 => {
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x440076; continue; }
  pc = 0x44006c; continue;
 }
 0x44006c => {
  { let v = 0x4ec558u32; cpu.push(v); }
  pc = 0x440141; continue;
 }
 0x440076 => {
  { let v: u32 = cpu.r32(0xa60db4u32).wrapping_add(0x8u32); cpu.w32(0xa60db4u32, v); }
  cpu.push(0x440082); f_0043fef0(cpu);
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x44008e); f_0043fef0(cpu);
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x44009a); f_0043ff10(cpu);
  { let v: u32 = cpu.r32(0xa60db4u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx.wrapping_add(0x6u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xa60db4u32, v); }
  cpu.push(0x4400b2); f_0043fef0(cpu);
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.eax = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v: u32 = cpu.edx & 0x7u32; cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.sar32(cpu.esi, 3u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, 0x1u32); }
  { let v: u32 = cpu.esi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x4400d0; continue; }
  pc = 0x4400c9; continue;
 }
 0x4400c9 => {
  { let v = 0x4ec53cu32; cpu.push(v); }
  pc = 0x440141; continue;
 }
 0x4400d0 => {
  { let v = 0x4ec534u32; cpu.push(v); }
  cpu.push(0x4400da); f_0043ffc0(cpu);
  { let v: u32 = cpu.r32(0xa60db4u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4400ed; continue; }
  pc = 0x4400e6; continue;
 }
 0x4400e6 => {
  { let v = 0x4ec520u32; cpu.push(v); }
  pc = 0x440141; continue;
 }
 0x4400ed => {
  { let v: u32 = cpu.r32(0xa60db4u32).wrapping_add(0x4u32); cpu.w32(0xa60db4u32, v); }
  cpu.push(0x4400f9); f_0043ff10(cpu);
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.esi; cpu.idiv32(v); }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x44012a; continue; }
  pc = 0x440104; continue;
 }
 0x440104 => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (cpu.sf == cpu.of) { pc = 0x44012e; continue; }
  pc = 0x440108; continue;
 }
 0x440108 => {
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x4ec500u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x440119); f_0042d340(cpu);
  { let v: u32 = cpu.r32(0xa60db4u32); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.ebx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  pc = 0x440149; continue;
 }
 0x44012a => {
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  pc = 0x44012e; continue;
 }
 0x44012e => {
  { let v: u32 = cpu.r32(0xa60db4u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.ebx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  pc = 0x440149; continue;
 }
 0x440141 => {
  cpu.push(0x440146); f_0042d110(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x440149; continue;
 }
 0x440149 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x6u32; cpu.ecx = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00443165(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x443165); }
 let mut pc: u32 = 0x443165;
 loop { match pc {
 0x443165 => {
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = 0x7fffffffu32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x9c3b60u32; cpu.ebx = v; }
  pc = 0x443178; continue;
 }
 0x443178 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x14u32); cpu.esp = v; }
  { let v: u32 = 0x5u32; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.esi = v; }
  { let v: u32 = cpu.esp; cpu.edi = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.esp.wrapping_sub(0x14u32); cpu.esp = v; }
  { let v: u32 = 0x5u32; cpu.ecx = v; }
  { let v: u32 = 0x44u32.wrapping_add(cpu.esp); cpu.esi = v; }
  { let v: u32 = cpu.esp; cpu.edi = v; }
  { cpu.movs(4, true); }
  cpu.push(0x44319b); f_0043b760(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x28u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4431c1; continue; }
  pc = 0x4431a2; continue;
 }
 0x4431a2 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (cpu.sf == cpu.of) { pc = 0x4431b5; continue; }
  pc = 0x4431ad; continue;
 }
 0x4431ad => {
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  pc = 0x4431b5; continue;
 }
 0x4431b5 => {
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x20u32); cpu.ebx = v; }
  { cpu.sub32(cpu.ebp, 0x400u32); }
  if (cpu.sf != cpu.of) { pc = 0x443178; continue; }
  pc = 0x4431c1; continue;
 }
 0x4431c1 => {
  { cpu.sub32(cpu.ebp, 0x400u32); }
  if !cpu.zf { pc = 0x443211; continue; }
  pc = 0x4431c9; continue;
 }
 0x4431c9 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.ebp; cpu.ebx = v; }
  { let v: u32 = cpu.shl32(cpu.ebx, 5u32); cpu.ebx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x9c3b60u32); cpu.ebx = v; }
  cpu.push(0x4431dd); f_004c28f5(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 16u32); cpu.esi = v; }
  cpu.push(0x4431e7); f_004c28f5(cpu);
  { let v: u32 = cpu.esi ^ cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x9c3b48u32); cpu.eax = v; }
  { let v: u32 = cpu.esi ^ cpu.eax; cpu.esi = v; }
  { let v: u32 = 0x5u32; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x14u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.r32(0x9c3b48u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x9c3b48u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.ebx), v); }
  pc = 0x443211; continue;
 }
 0x443211 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x14u32); cpu.esp = v; }
  { let v: u32 = 0x5u32; cpu.ecx = v; }
  { let v: u32 = 0x30u32.wrapping_add(cpu.esp); cpu.esi = v; }
  { let v: u32 = cpu.esp; cpu.edi = v; }
  { cpu.movs(4, true); }
  cpu.push(0x443226); f_00459ac0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x443258; continue; }
  pc = 0x44322d; continue;
 }
 0x44322d => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = 0x5u32; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x4ece0cu32; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x14u32); cpu.esp = v; }
  { let v: u32 = 0x38u32.wrapping_add(cpu.esp); cpu.esi = v; }
  { let v: u32 = cpu.esp; cpu.edi = v; }
  { cpu.movs(4, true); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x44324d); f_0043b9c0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x443258 => {
  { let v: u8 = cpu.r8(0x9cbb78u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if !cpu.zf { pc = 0x4432ff; continue; }
  pc = 0x443265; continue;
 }
 0x443265 => {
  { cpu.sub32(cpu.r32(0x9cbb74u32), 0x1u32); }
  if cpu.zf { pc = 0x4432ff; continue; }
  pc = 0x443272; continue;
 }
 0x443272 => {
  { let v = 0x4e2434u32; cpu.push(v); }
  { let v = 0x4e23e0u32; cpu.push(v); }
  cpu.push(0x443281); f_0042d110(cpu);
  { let v = 0x9cbb74u32; cpu.push(v); }
  { let v = 0x4e2434u32; cpu.push(v); }
  cpu.push(0x443290); f_0043ba40(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4432ac; continue; }
  pc = 0x443297; continue;
 }
 0x443297 => {
  { let v = 0x4e23c4u32; cpu.push(v); }
  cpu.push(0x4432a1); f_0042d110(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4432ac => {
  { let v = 0x6d30u32; cpu.push(v); }
  cpu.push(0x4432b6); f_0043d330(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x9cbb86u32, v); }
  cpu.push(0x4432c2); f_0043d330(cpu);
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u8 = cpu.r8(0x9cbb7bu32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x9cbb7au32); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x9cbb78u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x9cbb79u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.ecx & 0xffu32; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x4e2434u32; cpu.push(v); }
  { let v = 0x4e23a4u32; cpu.push(v); }
  cpu.push(0x4432fc); f_0042d110(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x24u32); cpu.esp = v; }
  pc = 0x4432ff; continue;
 }
 0x4432ff => {
  { let v: u32 = cpu.r32(0x9c3b48u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.ecx); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0x1388u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x443348; continue; }
  pc = 0x443312; continue;
 }
 0x443312 => {
  { let v = 0x4ecdf0u32; cpu.push(v); }
  cpu.push(0x44331c); f_0042d2a0(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x5u32; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.esi = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4ece0cu32; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.edi = v; }
  { cpu.movs(4, true); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x44333d); f_0043b9c0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x443348 => {
  { cpu.sub32(cpu.r32(0x9cbb74u32), 0x1u32); }
  if cpu.zf { pc = 0x4433c9; continue; }
  pc = 0x443351; continue;
 }
 0x443351 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x14u32); cpu.esp = v; }
  { let v: u32 = 0x5u32; cpu.ecx = v; }
  { let v: u32 = 0x30u32.wrapping_add(cpu.esp); cpu.esi = v; }
  { let v: u32 = cpu.esp; cpu.edi = v; }
  { cpu.movs(4, true); }
  cpu.push(0x443366); f_0043b630(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4ecdd0u32; cpu.push(v); }
  cpu.push(0x443371); f_0042d2a0(cpu);
  { let v: u32 = cpu.r32(0x3fu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x3eu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x3du32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx & 0xffu32; cpu.ecx = v; }
  { let v: u32 = cpu.edx & 0xffu32; cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ebp, 5u32); cpu.ebp = v; }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x9c3b74u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx & 0xffu32; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x4ecdb0u32; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x14u32); cpu.esp = v; }
  { let v: u32 = 0x5u32; cpu.ecx = v; }
  { let v: u32 = 0x9cbb74u32; cpu.esi = v; }
  { let v: u32 = cpu.esp; cpu.edi = v; }
  { cpu.movs(4, true); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x4433c6); f_0043b9c0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x30u32); cpu.esp = v; }
  pc = 0x4433c9; continue;
 }
 0x4433c9 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00443265(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x443265); }
 let mut pc: u32 = 0x443265;
 loop { match pc {
 0x443265 => {
  { cpu.sub32(cpu.r32(0x9cbb74u32), 0x1u32); }
  if cpu.zf { pc = 0x4432ff; continue; }
  pc = 0x443272; continue;
 }
 0x443272 => {
  { let v = 0x4e2434u32; cpu.push(v); }
  { let v = 0x4e23e0u32; cpu.push(v); }
  cpu.push(0x443281); f_0042d110(cpu);
  { let v = 0x9cbb74u32; cpu.push(v); }
  { let v = 0x4e2434u32; cpu.push(v); }
  cpu.push(0x443290); f_0043ba40(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4432ac; continue; }
  pc = 0x443297; continue;
 }
 0x443297 => {
  { let v = 0x4e23c4u32; cpu.push(v); }
  cpu.push(0x4432a1); f_0042d110(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4432ac => {
  { let v = 0x6d30u32; cpu.push(v); }
  cpu.push(0x4432b6); f_0043d330(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x9cbb86u32, v); }
  cpu.push(0x4432c2); f_0043d330(cpu);
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u8 = cpu.r8(0x9cbb7bu32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x9cbb7au32); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x9cbb78u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x9cbb79u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.ecx & 0xffu32; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x4e2434u32; cpu.push(v); }
  { let v = 0x4e23a4u32; cpu.push(v); }
  cpu.push(0x4432fc); f_0042d110(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x24u32); cpu.esp = v; }
  pc = 0x4432ff; continue;
 }
 0x4432ff => {
  { let v: u32 = cpu.r32(0x9c3b48u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.ecx); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0x1388u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x443348; continue; }
  pc = 0x443312; continue;
 }
 0x443312 => {
  { let v = 0x4ecdf0u32; cpu.push(v); }
  cpu.push(0x44331c); f_0042d2a0(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x5u32; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.esi = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4ece0cu32; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.edi = v; }
  { cpu.movs(4, true); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x44333d); f_0043b9c0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x443348 => {
  { cpu.sub32(cpu.r32(0x9cbb74u32), 0x1u32); }
  if cpu.zf { pc = 0x4433c9; continue; }
  pc = 0x443351; continue;
 }
 0x443351 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x14u32); cpu.esp = v; }
  { let v: u32 = 0x5u32; cpu.ecx = v; }
  { let v: u32 = 0x30u32.wrapping_add(cpu.esp); cpu.esi = v; }
  { let v: u32 = cpu.esp; cpu.edi = v; }
  { cpu.movs(4, true); }
  cpu.push(0x443366); f_0043b630(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4ecdd0u32; cpu.push(v); }
  cpu.push(0x443371); f_0042d2a0(cpu);
  { let v: u32 = cpu.r32(0x3fu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x3eu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x3du32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx & 0xffu32; cpu.ecx = v; }
  { let v: u32 = cpu.edx & 0xffu32; cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ebp, 5u32); cpu.ebp = v; }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x9c3b74u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx & 0xffu32; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x4ecdb0u32; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x14u32); cpu.esp = v; }
  { let v: u32 = 0x5u32; cpu.ecx = v; }
  { let v: u32 = 0x9cbb74u32; cpu.esi = v; }
  { let v: u32 = cpu.esp; cpu.edi = v; }
  { cpu.movs(4, true); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x4433c6); f_0043b9c0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x30u32); cpu.esp = v; }
  pc = 0x4433c9; continue;
 }
 0x4433c9 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00443341(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x443341); }
 let mut pc: u32 = 0x443341;
 loop { match pc {
 0x443341 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00444e45(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x444e45); }
 let mut pc: u32 = 0x444e45;
 loop { match pc {
 0x444e45 => {
  { cpu.stos(4, false); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x667264u32; cpu.push(v); }
  cpu.push(0x444e55); f_0043ce10(cpu);
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0xcu32; cpu.ecx = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x30u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00450020(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x450020); }
 let mut pc: u32 = 0x450020;
 loop { match pc {
 0x450020 => {
  { let v: u32 = cpu.r32(0x26cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4500fc; continue; }
  pc = 0x45002f; continue;
 }
 0x45002f => {
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = 0x5u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  pc = 0x45003c; continue;
 }
 0x45003c => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ebp)), cpu.esi); }
  if !cpu.zf { pc = 0x4500e7; continue; }
  pc = 0x450045; continue;
 }
 0x450045 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0xa0u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 4u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.ecx); cpu.edx = v; }
  { let v = cpu.rf32(0x90u32.wrapping_add(cpu.esp).wrapping_add(cpu.ecx.wrapping_mul(1))); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x8u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x94u32.wrapping_add(cpu.esp).wrapping_add(cpu.ecx.wrapping_mul(1))); cpu.fpush(v); }
  { let v: u32 = 0x90u32.wrapping_add(cpu.esp).wrapping_add(cpu.ecx.wrapping_mul(1)); cpu.ecx = v; }
  { let v = cpu.st(0) * cpu.rf32(0x4u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xfffffffcu32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.edx), v); cpu.fpop(); }
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x8u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xfffffffcu32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.edx), v); cpu.fpop(); }
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x8u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xfffffffcu32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.edx), v); cpu.fpop(); }
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x8u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xfffffffcu32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.edi); cpu.ecx = v; }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v = cpu.st(0); cpu.wf32(0xcu32.wrapping_add(cpu.edx), v); cpu.fpop(); }
  pc = 0x4500e7; continue;
 }
 0x4500e7 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebp.wrapping_add(0x4u32); cpu.ebp = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x10u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x45003c; continue; }
  pc = 0x4500fc; continue;
 }
 0x4500fc => {
  { let v: u32 = cpu.edi; cpu.ebp = v; }
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.ebp, 4u32); cpu.ebp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x94u32.wrapping_add(cpu.esp).wrapping_add(cpu.ebp.wrapping_mul(1)); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x450113); f_0043c980(cpu);
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.rf32(0x68u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0xbcu32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v: u32 = cpu.eax.wrapping_add(0xfffffffeu32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v = cpu.st(0); cpu.wf32(0x1cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x64u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0xc0u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x68u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0xc4u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x24u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  if (cpu.sf != cpu.of) { pc = 0x450417; continue; }
  pc = 0x450153; continue;
 }
 0x450153 => {
  { let v: u32 = 0xbcu32.wrapping_add(cpu.esp).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  pc = 0x450163; continue;
 }
 0x450163 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 4u32); cpu.eax = v; }
  { let v: u32 = cpu.r16(0x30u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(1))) as i16 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = 0x28u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(1)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x10u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4d57e0u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x60u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r16(0xau32.wrapping_add(cpu.eax)) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x10u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4d57e0u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x64u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r16(0xcu32.wrapping_add(cpu.eax)) as i16 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x10u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4d57e0u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x68u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r16(0x0u32.wrapping_add(cpu.eax)) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x10u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4d57dcu32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x50u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r16(0x2u32.wrapping_add(cpu.eax)) as i16 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x10u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4d57dcu32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x54u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r16(0x4u32.wrapping_add(cpu.eax)) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x10u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4d57dcu32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x58u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r16(0x6u32.wrapping_add(cpu.eax)) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0xa0u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = (cpu.r32(0x10u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ebp); cpu.eax = v; }
  { let v = cpu.st(0) * cpu.rf32(0x4d57dcu32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x5cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x5cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x0u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x54u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x8u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x50u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xcu32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x58u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v = cpu.rf32(0x58u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x0u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x54u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xcu32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x5cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x50u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x8u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v = cpu.rf32(0x5cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x8u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x58u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xcu32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x50u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x54u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x0u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v = cpu.rf32(0x5cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xcu32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x50u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x0u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x54u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  { let v: u32 = 0xb0u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.edi); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x5cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x8u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = 0x64u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0xcu32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v: u32 = 0x2cu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x4502c2); f_0043c800(cpu);
  { let v = cpu.rf32(0xbcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x274u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v = cpu.st(0); cpu.wf32(0x1cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0xb4u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0xb8u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x24u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  if cpu.zf { pc = 0x4503df; continue; }
  pc = 0x450301; continue;
 }
 0x450301 => {
  { let v: u32 = cpu.r32(0x26cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4503df; continue; }
  pc = 0x450310; continue;
 }
 0x450310 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = 0x5u32; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x450322; continue;
 }
 0x450322 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.edx); }
  if !cpu.zf { pc = 0x4503d2; continue; }
  pc = 0x450330; continue;
 }
 0x450330 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0xa0u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 4u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.ecx); cpu.edx = v; }
  { let v = cpu.rf32(0x9cu32.wrapping_add(cpu.esp).wrapping_add(cpu.ecx.wrapping_mul(1))); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xfffffffcu32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x90u32.wrapping_add(cpu.esp).wrapping_add(cpu.ecx.wrapping_mul(1))); cpu.fpush(v); }
  { let v: u32 = 0x90u32.wrapping_add(cpu.esp).wrapping_add(cpu.ecx.wrapping_mul(1)); cpu.ecx = v; }
  { let v = cpu.st(0) * cpu.rf32(0x8u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x8u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.edx), v); cpu.fpop(); }
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xfffffffcu32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x8u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.edx), v); cpu.fpop(); }
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x8u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x0u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xfffffffcu32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.edx), v); cpu.fpop(); }
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x8u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xfffffffcu32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.edi); cpu.ecx = v; }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v = cpu.st(0); cpu.wf32(0xcu32.wrapping_add(cpu.edx), v); cpu.fpop(); }
  pc = 0x4503d2; continue;
 }
 0x4503d2 => {
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x10u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  if !cpu.zf { pc = 0x450322; continue; }
  pc = 0x4503df; continue;
 }
 0x4503df => {
  { let v: u32 = cpu.edi; cpu.ebp = v; }
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.ebp, 4u32); cpu.ebp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x94u32.wrapping_add(cpu.esp).wrapping_add(cpu.ebp.wrapping_mul(1)); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4503f6); f_0043c980(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(0x4u32); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x450163; continue; }
  pc = 0x450413; continue;
 }
 0x450413 => {
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  pc = 0x450417; continue;
 }
 0x450417 => {
  { let v = cpu.rf32(0x264u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xa4u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x1cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0) * cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x24u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x450540; continue;
 }
 0x450540 => {
  { let v: u32 = cpu.r32(0x250u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0xcu32; cpu.ecx = v; }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x23cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046006c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46006c); }
 let mut pc: u32 = 0x46006c;
 loop { match pc {
 0x46006c => {
  { let v = cpu.st(0) / (cpu.r32(0x50u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x34u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4601c8; continue; }
  pc = 0x46007a; continue;
 }
 0x46007a => {
  { let v: u32 = 0x0u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x6u32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  pc = 0x46008e; continue;
 }
 0x46008e => {
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x0u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4601a0; continue; }
  pc = 0x46009e; continue;
 }
 0x46009e => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x3u32; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  pc = 0x4600b4; continue;
 }
 0x4600b4 => {
  { let v = (cpu.r32(0x10u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x34u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  cpu.push(0x4600c1); f_004c22b8(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.imul2_32(cpu.esi, cpu.r32(0xd3e3c8u32)); cpu.esi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0x4u32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x50u32.wrapping_add(cpu.esp), v); }
  pc = 0x4600e1; continue;
 }
 0x4600e1 => {
  { let v = (cpu.r32(0x50u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x38u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  cpu.push(0x4600ee); f_004c22b8(cpu);
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(1))); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.edx); cpu.edi = v; }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp.wrapping_add(cpu.ecx); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(cpu.edx); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x50u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x4600e1; continue; }
  pc = 0x460122; continue;
 }
 0x460122 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x4600b4; continue; }
  pc = 0x46013a; continue;
 }
 0x46013a => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = 0x2aaaaaabu32; cpu.eax = v; }
  { let v = cpu.ebx; cpu.imul32(v); }
  { let v: u32 = cpu.sar32(cpu.edx, 1u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.shr32(cpu.eax, 31u32); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = 0x2aaaaaabu32; cpu.eax = v; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v = cpu.ebp; cpu.imul32(v); }
  { let v: u32 = cpu.sar32(cpu.edx, 1u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.shr32(cpu.eax, 31u32); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = 0x2aaaaaabu32; cpu.eax = v; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x1u32.wrapping_add(cpu.ecx), v); }
  { let v = cpu.edi; cpu.imul32(v); }
  { let v: u32 = cpu.sar32(cpu.edx, 1u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.shr32(cpu.eax, 31u32); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x2u32.wrapping_add(cpu.ecx), v); }
  { cpu.sub32(cpu.esi, cpu.eax); }
  { let v: u32 = cpu.esi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { pc = 0x46009e; continue; }
  pc = 0x460198; continue;
 }
 0x460198 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  pc = 0x4601a0; continue;
 }
 0x4601a0 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x3u32); cpu.ebx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x46008e; continue; }
  pc = 0x4601c4; continue;
 }
 0x4601c4 => {
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  pc = 0x4601c8; continue;
 }
 0x4601c8 => {
  { let v: u32 = cpu.r32(0xcdc600u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4601ea; continue; }
  pc = 0x4601d1; continue;
 }
 0x4601d1 => {
  { let v: u32 = cpu.r32(0xd3e3bcu32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4601ea; continue; }
  pc = 0x4601da; continue;
 }
 0x4601da => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u32 = 0x12u32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x4601e7); f_0046e040(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x4601ea; continue;
 }
 0x4601ea => {
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0xcdbd28u32); cpu.push(0x4601fb); cpu.call(t);
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0xcdbcd8u32); cpu.push(0x460202); cpu.call(t);
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.r32(0xcdbcd8u32); cpu.push(0x460209); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x34u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00472b34(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x472b34); }
 let mut pc: u32 = 0x472b34;
 loop { match pc {
 0x472b34 => {
  { let v = 0x4f8128u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.r32(0xcdbcc0u32); cpu.push(0x472b40); cpu.call(t);
  { let v: u32 = cpu.r32(0x4d5248u32); cpu.ebx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  let t = cpu.ebx; cpu.push(0x472b4b); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4d524cu32); cpu.push(0x472b52); cpu.call(t);
  { let v: u32 = cpu.r32(0x4d5050u32); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v = 0xcu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x472b5f); cpu.call(t);
  { let v = 0x8u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdad58u32, v); }
  let t = cpu.edi; cpu.push(0x472b69); cpu.call(t);
  { let v = 0xau32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdad5cu32, v); }
  let t = cpu.edi; cpu.push(0x472b73); cpu.call(t);
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdad60u32, v); }
  let t = cpu.ebx; cpu.push(0x472b7b); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4d5244u32); cpu.push(0x472b82); cpu.call(t);
  { let v: u32 = cpu.r32(0xd3e3b4u32); cpu.eax = v; }
  { let v: u32 = 0x2u32; cpu.ebx = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if !cpu.zf { pc = 0x472bb5; continue; }
  pc = 0x472b90; continue;
 }
 0x472b90 => {
  { let v = 0x4df958u32; cpu.push(v); }
  { let v = 0x4f30acu32; cpu.push(v); }
  let t = cpu.r32(0xcdbce8u32); cpu.push(0x472ba0); cpu.call(t);
  { let v: u32 = cpu.r32(0x9b3f10u32); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x14u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0xd3e3b4u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x472c07; continue; }
  pc = 0x472bb5; continue;
 }
 0x472bb5 => {
  { let v: u32 = cpu.r32(0xcdad58u32); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0xfu32); }
  if (cpu.sf != cpu.of) { pc = 0x472bc5; continue; }
  pc = 0x472bc0; continue;
 }
 0x472bc0 => {
  { cpu.sub32(cpu.edx, 0x18u32); }
  if !cpu.zf { pc = 0x472c16; continue; }
  pc = 0x472bc5; continue;
 }
 0x472bc5 => {
  { let v: u32 = cpu.r32(0x14cu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebp); }
  if cpu.zf { pc = 0x472be2; continue; }
  pc = 0x472bd0; continue;
 }
 0x472bd0 => {
  { cpu.sub32(cpu.r32(0x150u32.wrapping_add(cpu.esp)), cpu.ebp); }
  if !cpu.zf { pc = 0x472c2a; continue; }
  pc = 0x472bd9; continue;
 }
 0x472bd9 => {
  { cpu.sub32(cpu.esi, 0xfu32); }
  if (cpu.sf != cpu.of) { pc = 0x47305c; continue; }
  pc = 0x472be2; continue;
 }
 0x472be2 => {
  { let v = 0x31u32; cpu.push(v); }
  { let v = 0x4f8110u32; cpu.push(v); }
  { let v = 0x4f8000u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.r32(0x4d51e0u32); cpu.push(0x472bf5); cpu.call(t);
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.zf { pc = 0x472c0e; continue; }
  pc = 0x472bfa; continue;
 }
 0x472bfa => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x130u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x472c07 => {
  { let v: u32 = cpu.r32(0x14cu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  pc = 0x472c0e; continue;
 }
 0x472c0e => {
  { let v: u32 = cpu.r32(0xcdad58u32); cpu.edx = v; }
  pc = 0x472c1d; continue;
 }
 0x472c16 => {
  { let v: u32 = cpu.r32(0x14cu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  pc = 0x472c1d; continue;
 }
 0x472c1d => {
  { cpu.sub32(cpu.r32(0x150u32.wrapping_add(cpu.esp)), cpu.ebp); }
  if cpu.zf { pc = 0x47305c; continue; }
  pc = 0x472c2a; continue;
 }
 0x472c2a => {
  { let v: u32 = 0x25u32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.edi = v; }
  { cpu.stos(4, true); }
  { let v: u32 = cpu.r32(0xd3e3c8u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xd3e3ccu32); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x84u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xd3e47cu32); cpu.eax = v; }
  { let v: u16 = 0x94u16; cpu.w16(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x88u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x180000u32; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if cpu.zf { pc = 0x472c7a; continue; }
  pc = 0x472c6b; continue;
 }
 0x472c6b => {
  { let v: u32 = cpu.eax; cpu.w32(0x90u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x580000u32; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  pc = 0x472c7a; continue;
 }
 0x472c7a => {
  { cpu.sub32(cpu.esi, cpu.ebp); }
  if cpu.zf { pc = 0x472cb3; continue; }
  pc = 0x472c7e; continue;
 }
 0x472c7e => {
  { cpu.sub32(cpu.r32(0xcdad50u32), cpu.ebp); }
  if cpu.zf { pc = 0x472ca2; continue; }
  pc = 0x472c86; continue;
 }
 0x472c86 => {
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax | 0x40000u32; cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x84u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { let v = 0x4f7fe4u32; cpu.push(v); }
  pc = 0x472cb9; continue;
 }
 0x472ca2 => {
  { let v = 0x4f7fa4u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.r32(0xcdbcc0u32); cpu.push(0x472cae); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x472cc3; continue;
 }
 0x472cb3 => {
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x4f7f7cu32; cpu.push(v); }
  pc = 0x472cb9; continue;
 }
 0x472cb9 => {
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.r32(0xcdbcc0u32); cpu.push(0x472cc0); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x472cc3; continue;
 }
 0x472cc3 => {
  { cpu.sub32(cpu.r32(0xcdad64u32), cpu.ebp); }
  if cpu.zf { pc = 0x472d24; continue; }
  pc = 0x472ccb; continue;
 }
 0x472ccb => {
  { let v = 0x4f7f4cu32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.r32(0xcdbcc0u32); cpu.push(0x472cd7); cpu.call(t);
  { let v: u32 = cpu.r32(0xd3e3ccu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xd3e3c8u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x14cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x472cf5); f_004730e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x472db0; continue; }
  pc = 0x472d00; continue;
 }
 0x472d00 => {
  { let v = 0x4f7f2cu32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.r32(0xcdbcc0u32); cpu.push(0x472d0c); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.r32(0x4d529cu32); cpu.push(0x472d17); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x130u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x472d24 => {
  { let v = 0x4f7f18u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.r32(0xcdbcc0u32); cpu.push(0x472d30); cpu.call(t);
  { let v: u32 = cpu.r32(0x4d529cu32); cpu.ebx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x472d42); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebp); }
  if !cpu.zf { pc = 0x472dfc; continue; }
  pc = 0x472d4c; continue;
 }
 0x472d4c => {
  { let v = 0x4f2204u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.r32(0xcdbcc0u32); cpu.push(0x472d58); cpu.call(t);
  { let v: u32 = cpu.r32(0x154u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xd3e3ccu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xd3e3c8u32); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x154u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x472d7c); f_004730e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x472da6; continue; }
  pc = 0x472d83; continue;
 }
 0x472d83 => {
  { let v = 0x4f7f2cu32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.r32(0xcdbcc0u32); cpu.push(0x472d8f); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x472d96); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x130u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x472da6 => {
  { let v: u32 = 0x1u32; cpu.w32(0xcdad64u32, v); }
  pc = 0x472db0; continue;
 }
 0x472db0 => {
  { let v: u32 = 0x25u32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.edi = v; }
  { cpu.stos(4, true); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u16 = 0x94u16; cpu.w16(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.r32(0x4d52a0u32); cpu.push(0x472dd2); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x472de3; continue; }
  pc = 0x472dd6; continue;
 }
 0x472dd6 => {
  { let v: u32 = cpu.r32(0x90u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xd3e3d4u32, v); }
  pc = 0x472de3; continue;
 }
 0x472de3 => {
  { let v: u32 = cpu.r32(0x150u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xd3e3d8u32, v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x130u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x472dfc => {
  { let v = 0x4f7f0cu32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.r32(0xcdbcc0u32); cpu.push(0x472e08); cpu.call(t);
  { let v: u32 = 0x5u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0x6u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x472e80; continue; }
  pc = 0x472e13; continue;
 }
 0x472e13 => {
  pc = cpu.r32(0x4730a8u32.wrapping_add(cpu.eax.wrapping_mul(4))); continue;
 }
 0x472e1a => {
  { let v = 0x4f7ef8u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.r32(0xcdbcc0u32); cpu.push(0x472e26); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x472e90; continue;
 }
 0x472e2b => {
  { let v = 0x4f7eecu32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.r32(0xcdbcc0u32); cpu.push(0x472e37); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x472e90; continue;
 }
 0x472e3c => {
  { let v = 0x4f7ee0u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.r32(0xcdbcc0u32); cpu.push(0x472e48); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x472e90; continue;
 }
 0x472e4d => {
  { let v = 0x4f7eccu32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.r32(0xcdbcc0u32); cpu.push(0x472e59); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x472e90; continue;
 }
 0x472e5e => {
  { let v = 0x4f7ec0u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.r32(0xcdbcc0u32); cpu.push(0x472e6a); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x472e90; continue;
 }
 0x472e6f => {
  { let v = 0x4f7eb0u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.r32(0xcdbcc0u32); cpu.push(0x472e7b); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x472e90; continue;
 }
 0x472e80 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x4f7e9cu32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.r32(0xcdbcc0u32); cpu.push(0x472e8d); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x472e90; continue;
 }
 0x472e90 => {
  { let v = 0x4f7e78u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.r32(0xcdbcc0u32); cpu.push(0x472e9c); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = 0xacu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.r32(0x4d52a0u32); cpu.push(0x472eb1); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x472ef4; continue; }
  pc = 0x472eb5; continue;
 }
 0x472eb5 => {
  { let v: u32 = cpu.r32(0x118u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xd3e3c8u32); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if cpu.cf { pc = 0x472edf; continue; }
  pc = 0x472ec5; continue;
 }
 0x472ec5 => {
  { let v: u32 = cpu.r32(0x11cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xd3e3ccu32); cpu.eax = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if cpu.cf { pc = 0x472edf; continue; }
  pc = 0x472ed5; continue;
 }
 0x472ed5 => {
  { cpu.sub32(cpu.r32(0x114u32.wrapping_add(cpu.esp)), 0xfu32); }
  if !cpu.cf { pc = 0x472f2a; continue; }
  pc = 0x472edf; continue;
 }
 0x472edf => {
  { let v: u32 = 0xacu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.r32(0x4d52a0u32); cpu.push(0x472ef0); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x472eb5; continue; }
  pc = 0x472ef4; continue;
 }
 0x472ef4 => {
  { let v = 0x4f7e6cu32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.r32(0xcdbcc0u32); cpu.push(0x472f00); cpu.call(t);
  { let v: u32 = 0x5u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0x6u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x472ff4; continue; }
  pc = 0x472f0f; continue;
 }
 0x472f0f => {
  pc = cpu.r32(0x4730c4u32.wrapping_add(cpu.eax.wrapping_mul(4))); continue;
 }
 0x472f16 => {
  { let v = 0x4f7ef8u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.r32(0xcdbcc0u32); cpu.push(0x472f22); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x473004; continue;
 }
 0x472f2a => {
  { cpu.sub32(cpu.edi, 0xffffffffu32); }
  if cpu.zf { pc = 0x472ef4; continue; }
  pc = 0x472f2f; continue;
 }
 0x472f2f => {
  { let v: u32 = 0xacu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x472f3b); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebp); }
  if !cpu.zf { pc = 0x472ef4; continue; }
  pc = 0x472f41; continue;
 }
 0x472f41 => {
  { let v = 0x4f7e64u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.r32(0xcdbcc0u32); cpu.push(0x472f4d); cpu.call(t);
  { let v: u32 = cpu.r32(0x154u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xd3e3ccu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xd3e3c8u32); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x154u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x472f71); f_004730e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x472da6; continue; }
  pc = 0x472f7c; continue;
 }
 0x472f7c => {
  { let v = 0x4f7f2cu32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.r32(0xcdbcc0u32); cpu.push(0x472f88); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x472f8f); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x130u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x472f9f => {
  { let v = 0x4f7eecu32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.r32(0xcdbcc0u32); cpu.push(0x472fab); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x473004; continue;
 }
 0x472fb0 => {
  { let v = 0x4f7ee0u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.r32(0xcdbcc0u32); cpu.push(0x472fbc); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x473004; continue;
 }
 0x472fc1 => {
  { let v = 0x4f7eccu32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.r32(0xcdbcc0u32); cpu.push(0x472fcd); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x473004; continue;
 }
 0x472fd2 => {
  { let v = 0x4f7ec0u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.r32(0xcdbcc0u32); cpu.push(0x472fde); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x473004; continue;
 }
 0x472fe3 => {
  { let v = 0x4f7eb0u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.r32(0xcdbcc0u32); cpu.push(0x472fef); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x473004; continue;
 }
 0x472ff4 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x4f7e9cu32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.r32(0xcdbcc0u32); cpu.push(0x473001); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x473004; continue;
 }
 0x473004 => {
  { let v = 0x4f7f2cu32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.r32(0xcdbcc0u32); cpu.push(0x473010); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x473017); cpu.call(t);
  { let v: u32 = cpu.r32(0x14cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xd3e3ccu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xd3e3c8u32); cpu.edx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.w32(0xcdad64u32, v); }
  { let v: u32 = cpu.ebp; cpu.w32(0xd3e3d8u32, v); }
  cpu.push(0x473047); f_004730e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x130u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x47305c => {
  { cpu.sub32(cpu.r32(0xcdad64u32), cpu.ebp); }
  if cpu.zf { pc = 0x47306c; continue; }
  pc = 0x473064; continue;
 }
 0x473064 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.r32(0x4d529cu32); cpu.push(0x47306c); cpu.call(t);
  pc = 0x47306c; continue;
 }
 0x47306c => {
  { let v: u32 = cpu.r32(0xd3e3ccu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xd3e3c8u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x144u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.w32(0xcdad64u32, v); }
  cpu.push(0x47308f); f_004730e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x472db0; continue; }
  pc = 0x47309a; continue;
 }
 0x47309a => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x130u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00473938(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x473938); }
 let mut pc: u32 = 0x473938;
 loop { match pc {
 0x473938 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x473962; continue; }
  pc = 0x47393c; continue;
 }
 0x47393c => {
  { let v: u32 = cpu.r32(0xcdad44u32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x4f8338u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0xcdbcc0u32); cpu.push(0x47394f); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x2830u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x473962 => {
  { let v: u32 = 0x1u32; cpu.w32(0xcdad54u32, v); }
  { let v: u32 = cpu.r32(0xcdad48u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x473a1a; continue; }
  pc = 0x473979; continue;
 }
 0x473979 => {
  { let v = 0x4f831cu32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  let t = cpu.r32(0xcdbcc0u32); cpu.push(0x473986); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad44u32); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0xcdb8a8u32); cpu.push(0x473996); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdad48u32, v); }
  if cpu.zf { pc = 0x4739ea; continue; }
  pc = 0x47399f; continue;
 }
 0x47399f => {
  { let v = 0x4f55d0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  let t = cpu.r32(0xcdbcc0u32); cpu.push(0x4739ac); cpu.call(t);
  { let v = 0x4f8300u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  let t = cpu.r32(0xcdbcc0u32); cpu.push(0x4739b9); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad48u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcdad44u32); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0xcdbc48u32); cpu.push(0x4739cf); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x473a0a; continue; }
  pc = 0x4739d3; continue;
 }
 0x4739d3 => {
  { let v: u32 = cpu.r32(0xcdad48u32); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0xcdbbb8u32); cpu.push(0x4739e0); cpu.call(t);
  { let v: u32 = 0x0u32; cpu.w32(0xcdad48u32, v); }
  pc = 0x4739ea; continue;
 }
 0x4739ea => {
  { let v = 0x4f2208u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  let t = cpu.r32(0xcdbcc0u32); cpu.push(0x4739f7); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x2830u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x473a0a => {
  { let v = 0x4f55d0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  let t = cpu.r32(0xcdbcc0u32); cpu.push(0x473a17); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x473a1a; continue;
 }
 0x473a1a => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x2830u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00474858(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x474858); }
 let mut pc: u32 = 0x474858;
 loop { match pc {
 0x4745fa => {
  { let v: u32 = cpu.r32(0x484u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x80u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { cpu.movs(1, true); }
  if cpu.zf { pc = 0x474697; continue; }
  pc = 0x474629; continue;
 }
 0x474629 => {
  { let v: u32 = 0x80u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = 0x2eu32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x474638); f_004c4870(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x474654; continue; }
  pc = 0x47463f; continue;
 }
 0x47463f => {
  { let v: u32 = 0x80u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = 0x2eu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x47464e); f_004c4870(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x474654; continue;
 }
 0x474654 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x34u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = 0x4f86ccu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x474664); f_004c20ee(cpu);
  { let v: u32 = 0x3cu32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = 0x80u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  pc = 0x474697; continue;
 }
 0x474697 => {
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = 0x80u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0xcdbd18u32); cpu.push(0x4746aa); cpu.call(t);
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x474b86; continue; }
  pc = 0x4746b9; continue;
 }
 0x4746b9 => {
  { let v: u32 = cpu.ebp; cpu.w32(0xcdad28u32, v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x4746c7); f_0043d370(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0x34504449u32); }
  if !cpu.zf { pc = 0x474b39; continue; }
  pc = 0x4746d5; continue;
 }
 0x4746d5 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4746e4); f_0043d370(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.zf { pc = 0x474713; continue; }
  pc = 0x4746ec; continue;
 }
 0x4746ec => {
  { let v: u32 = cpu.r32(0x484u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x4f8698u32; cpu.push(v); }
  { let v = 0x3u32; cpu.push(v); }
  let t = cpu.r32(0xcdbcc0u32); cpu.push(0x474704); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = 0x3u32; cpu.ebx = v; }
  pc = 0x474b59; continue;
 }
 0x474713 => {
  { let v: u32 = 0x3u32; cpu.w32(0x40u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x5cu32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x474723); f_0043d370(cpu);
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x48u32.wrapping_add(cpu.ebp), v); }
  let t = cpu.r32(0xcdbcd0u32); cpu.push(0x474732); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x5cu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x5cu32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x474744); f_0043d370(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x47475e); f_0043d370(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x474769); f_0043d370(cpu);
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x474775); f_0043d370(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x48u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x474781); f_0043d370(cpu);
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4cu32.wrapping_add(cpu.ebx), v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x47478d); f_0043d370(cpu);
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x54u32.wrapping_add(cpu.ebx), v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x474799); f_0043d370(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x50u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x58u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4747a5); f_0043d370(cpu);
  { let v: u32 = cpu.r32(0x5cu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x58u32.wrapping_add(cpu.ebx), v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x4747b1); f_0043d370(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x5cu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x2cu32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf == cpu.of) { pc = 0x4747e3; continue; }
  pc = 0x4747bf; continue;
 }
 0x4747bf => {
  { let v: u32 = cpu.r32(0x484u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x4f8678u32; cpu.push(v); }
  { let v = 0x3u32; cpu.push(v); }
  let t = cpu.r32(0xcdbcc0u32); cpu.push(0x4747d4); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = 0x3u32; cpu.ebx = v; }
  pc = 0x474b59; continue;
 }
 0x4747e3 => {
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 4u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x38u32); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.ecx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4748b1; continue; }
  pc = 0x474803; continue;
 }
 0x474803 => {
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x47480b; continue;
 }
 0x47480b => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.ebx); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x47481f); f_0043d390(cpu);
  { let v = cpu.st(0); cpu.wf32(0x24u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.edi); cpu.esi = v; }
  { let v: u32 = 0x3u32; cpu.ebp = v; }
  pc = 0x47482d; continue;
 }
 0x47482d => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x474836); f_0043d390(cpu);
  { let v = cpu.st(0); cpu.wf32(0xffffffe8u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x474842); f_0043d390(cpu);
  { let v = cpu.st(0); cpu.wf32(0xfffffff4u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x47484d); f_0043d390(cpu);
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  if !cpu.zf { pc = 0x47482d; continue; }
  pc = 0x474858; continue;
 }
 0x474858 => {
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 4u32); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, 0xfffffffcu32); }
  if (cpu.cf || cpu.zf) { pc = 0x47488f; continue; }
  pc = 0x47486b; continue;
 }
 0x47486b => {
  { let v: u32 = 0x38u32.wrapping_add(cpu.edi); cpu.esi = v; }
  pc = 0x47486e; continue;
 }
 0x47486e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x474876); f_0043d390(cpu);
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 4u32); cpu.eax = v; }
  { let v: u32 = cpu.shr32(cpu.eax, 2u32); cpu.eax = v; }
  { cpu.sub32(cpu.ebp, cpu.eax); }
  if cpu.cf { pc = 0x47486e; continue; }
  pc = 0x47488f; continue;
 }
 0x47488f => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { pc = 0x47480b; continue; }
  pc = 0x4748b1; continue;
 }
 0x4748b1 => {
  { let v: u32 = cpu.r32(0x58u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x474b29; continue; }
  pc = 0x4748c7; continue;
 }
 0x4748c7 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.ebp.wrapping_add(cpu.eax); cpu.ebp = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x474b14; continue; }
  pc = 0x4748dc; continue;
 }
 0x4748dc => {
  { let v: u32 = cpu.r32(0x484u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x4748f0; continue;
 }
 0x4748e7 => {
  { let v: u32 = cpu.r32(0x484u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x4748f0; continue;
 }
 0x4748f0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x4748f9); f_0043d370(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x94u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x474908); f_0043d370(cpu);
  { let v: u32 = cpu.r32(0x98u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x94u32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x47491a); f_0043d370(cpu);
  { let v: u32 = cpu.r32(0x8cu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x98u32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x47492c); f_0043d370(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x8cu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x90u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x47493e); f_0043d370(cpu);
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x90u32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x474950); f_0043d370(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xa4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8cu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0x3e8u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x47497f; continue; }
  pc = 0x474966; continue;
 }
 0x474966 => {
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x3e8u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x4f8640u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0xcdbcc4u32); cpu.push(0x47497c); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  pc = 0x47497f; continue;
 }
 0x47497f => {
  { let v: u32 = cpu.r32(0x94u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x1770u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4749a7; continue; }
  pc = 0x474990; continue;
 }
 0x474990 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x7d0u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x4f8604u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0xcdbcc4u32); cpu.push(0x4749a4); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  pc = 0x4749a7; continue;
 }
 0x4749a7 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x44u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x4749b8); f_004759b0(cpu);
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x4749ca; continue; }
  pc = 0x4749c2; continue;
 }
 0x4749c2 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x84u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4749d3; continue;
 }
 0x4749ca => {
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x84u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4749d3; continue;
 }
 0x4749d3 => {
  { let v: u32 = cpu.r32(0x98u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x94u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.ebp); cpu.esi = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x474a1a; continue; }
  pc = 0x4749e7; continue;
 }
 0x4749e7 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x4749ef); f_0043d370(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x4749fa); f_0043d370(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x474a06); f_0043d370(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x94u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0xcu32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x4749e7; continue; }
  pc = 0x474a1a; continue;
 }
 0x474a1a => {
  { let v: u32 = cpu.r32(0x90u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8cu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.ebp); cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x474af1; continue; }
  pc = 0x474a34; continue;
 }
 0x474a34 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x474a3d); f_0043d390(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v = cpu.st(0); cpu.wf32(0xcu32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x474a49); f_0043d390(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x474a55); f_0043d390(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x474a61); f_0043d390(cpu);
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v = cpu.st(0); cpu.wf32(0x18u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x474a6d); f_0043d390(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x1cu32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x474a79); f_0043d370(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.edi), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x474ad0; continue; }
  pc = 0x474a85; continue;
 }
 0x474a85 => {
  { let v: u32 = 0x28u32.wrapping_add(cpu.edi); cpu.esi = v; }
  pc = 0x474a88; continue;
 }
 0x474a88 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x474a91); f_0043d370(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x474a9c); f_0043d390(cpu);
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x474aa7); f_0043d390(cpu);
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x474ab3); f_0043d390(cpu);
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x474abf); f_0043d390(cpu);
  { let v = cpu.st(0); cpu.wf32(0xcu32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x14u32); cpu.esi = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x474a88; continue; }
  pc = 0x474ad0; continue;
 }
 0x474ad0 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8cu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0x24u32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { pc = 0x474a34; continue; }
  pc = 0x474af1; continue;
 }
 0x474af1 => {
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebp.wrapping_add(cpu.edi); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.edx); }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { pc = 0x4748e7; continue; }
  pc = 0x474b10; continue;
 }
 0x474b10 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  pc = 0x474b14; continue;
 }
 0x474b14 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.edx); }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { pc = 0x4748c7; continue; }
  pc = 0x474b29; continue;
 }
 0x474b29 => {
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = 0x1u32; cpu.esi = v; }
  { let v: u32 = 0x3u32; cpu.ebx = v; }
  pc = 0x474b59; continue;
 }
 0x474b39 => {
  { cpu.sub32(cpu.eax, 0x33504449u32); }
  if !cpu.zf { pc = 0x474b8f; continue; }
  pc = 0x474b40; continue;
 }
 0x474b40 => {
  { let v: u32 = cpu.r32(0x484u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x474b54); f_00474c10(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x474b59; continue;
 }
 0x474b59 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0xcdbd1cu32); cpu.push(0x474b64); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x474bbb; continue; }
  pc = 0x474b6b; continue;
 }
 0x474b6b => {
  { let v: u32 = cpu.r32(0x68u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xd3e414u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x68u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.ebx, cpu.r32(0x20u32.wrapping_add(cpu.ecx))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x474bbf; continue; }
  pc = 0x474b86; continue;
 }
 0x474b86 => {
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  if !cpu.sf { pc = 0x4745fa; continue; }
  pc = 0x474b8d; continue;
 }
 0x474b8d => {
  pc = 0x474bbf; continue;
 }
 0x474b8f => {
  { let v: u32 = cpu.r32(0x484u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x4f85d8u32; cpu.push(v); }
  { let v = 0x3u32; cpu.push(v); }
  let t = cpu.r32(0xcdbcc0u32); cpu.push(0x474ba4); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x474ba7; continue;
 }
 0x474ba7 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x40u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x470u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x474bbb => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x474ba7; continue; }
  pc = 0x474bbf; continue;
 }
 0x474bbf => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x474ba7; continue; }
  pc = 0x474bc7; continue;
 }
 0x474bc7 => {
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  if cpu.sf { pc = 0x474be4; continue; }
  pc = 0x474bca; continue;
 }
 0x474bca => {
  { let v: u32 = 0x50u32.wrapping_add(cpu.ebp).wrapping_add(cpu.ebx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.ecx = v; }
  pc = 0x474bd1; continue;
 }
 0x474bd1 => {
  { let v: u32 = cpu.r32(0x68u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.eax.wrapping_sub(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x68u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  if !cpu.zf { pc = 0x474bd1; continue; }
  pc = 0x474be4; continue;
 }
 0x474be4 => {
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x470u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0048352b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x48352b); }
 let mut pc: u32 = 0x48352b;
 loop { match pc {
 0x4834c8 => {
  { let v: u32 = cpu.r32(0x966c20u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(1))); cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), 0x3u32); }
  if !cpu.zf { pc = 0x483989; continue; }
  pc = 0x4834db; continue;
 }
 0x4834db => {
  { cpu.sub32(cpu.r32(0x44u32.wrapping_add(cpu.esi)), 0x2u32); }
  if cpu.zf { pc = 0x483989; continue; }
  pc = 0x4834e5; continue;
 }
 0x4834e5 => {
  { let v = cpu.rf32(0x40u32.wrapping_add(cpu.edi)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x40u32.wrapping_add(cpu.esi)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if cpu.zf { pc = 0x483989; continue; }
  pc = 0x4834f6; continue;
 }
 0x4834f6 => {
  { let v = cpu.rf32(0x34u32.wrapping_add(cpu.edi)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x34u32.wrapping_add(cpu.esi)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if cpu.zf { pc = 0x483989; continue; }
  pc = 0x483507; continue;
 }
 0x483507 => {
  { let v = cpu.rf32(0x38u32.wrapping_add(cpu.edi)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x38u32.wrapping_add(cpu.esi)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if cpu.zf { pc = 0x483989; continue; }
  pc = 0x483518; continue;
 }
 0x483518 => {
  { let v = cpu.rf32(0x3cu32.wrapping_add(cpu.edi)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x3cu32.wrapping_add(cpu.esi)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if cpu.zf { pc = 0x483989; continue; }
  pc = 0x483529; continue;
 }
 0x483529 => {
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  pc = 0x48352b; continue;
 }
 0x48352b => {
  { let v: u32 = cpu.ebp; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  pc = 0x483533; continue;
 }
 0x483533 => {
  { cpu.and32(cpu.ebp, cpu.ebp); }
  if cpu.zf { pc = 0x483541; continue; }
  pc = 0x483537; continue;
 }
 0x483537 => {
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.edi)); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.imul2_32(cpu.ebx, cpu.r32(0x48u32.wrapping_add(cpu.edi))); cpu.ebx = v; }
  pc = 0x483543; continue;
 }
 0x483541 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x483543; continue;
 }
 0x483543 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x48354a); f_00483320(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x483727; continue; }
  pc = 0x483555; continue;
 }
 0x483555 => {
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x483727; continue; }
  pc = 0x48356a; continue;
 }
 0x48356a => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.ebx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u32 = 0x88u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.ebp = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  pc = 0x48357b; continue;
 }
 0x48357b => {
  { let v: u32 = 0x0u32; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  pc = 0x483583; continue;
 }
 0x483583 => {
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x483595; continue; }
  pc = 0x48358b; continue;
 }
 0x48358b => {
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.imul2_32(cpu.ebx, cpu.r32(0x48u32.wrapping_add(cpu.esi))); cpu.ebx = v; }
  pc = 0x483597; continue;
 }
 0x483595 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x483597; continue;
 }
 0x483597 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x48359e); f_00483320(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x483629; continue; }
  pc = 0x4835a9; continue;
 }
 0x4835a9 => {
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.ecx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x483629; continue; }
  pc = 0x4835b6; continue;
 }
 0x4835b6 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.ebx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.edx = v; }
  { let v: u32 = 0x8cu32.wrapping_add(cpu.esi).wrapping_add(cpu.edx.wrapping_mul(4)); cpu.edx = v; }
  pc = 0x4835c3; continue;
 }
 0x4835c3 => {
  { let v = cpu.rf32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0xfffffff8u32.wrapping_add(cpu.edx)); cpu.set_st(0, v); }
  { let v = cpu.st(0).abs(); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x4d5708u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if cpu.zf { pc = 0x48361d; continue; }
  pc = 0x4835d8; continue;
 }
 0x4835d8 => {
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0xfffffffcu32.wrapping_add(cpu.edx)); cpu.set_st(0, v); }
  { let v = cpu.st(0).abs(); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x4d5708u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if cpu.zf { pc = 0x48361d; continue; }
  pc = 0x4835ed; continue;
 }
 0x4835ed => {
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x0u32.wrapping_add(cpu.edx)); cpu.set_st(0, v); }
  { let v = cpu.st(0).abs(); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x4d5708u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if cpu.zf { pc = 0x48361d; continue; }
  pc = 0x483601; continue;
 }
 0x483601 => {
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebp.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x48361d; continue;
 }
 0x48361d => {
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x2cu32); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x4835c3; continue; }
  pc = 0x483629; continue;
 }
 0x483629 => {
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x2u32); }
  { let v: u32 = cpu.eax; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { pc = 0x483583; continue; }
  pc = 0x48363b; continue;
 }
 0x48363b => {
  { let v: u32 = 0x0u32; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  pc = 0x483643; continue;
 }
 0x483643 => {
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x483651; continue; }
  pc = 0x48364b; continue;
 }
 0x48364b => {
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  pc = 0x483653; continue;
 }
 0x483651 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x483653; continue;
 }
 0x483653 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x48365e); f_004833b0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4836f5; continue; }
  pc = 0x483669; continue;
 }
 0x483669 => {
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.edx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4836f5; continue; }
  pc = 0x483676; continue;
 }
 0x483676 => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, cpu.r32(0x48u32.wrapping_add(cpu.esi))); cpu.eax = v; }
  { let v = cpu.rf32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = 0xau32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0x2u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v = cpu.st(0) - cpu.rf32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.set_st(0, v); }
  { let v = cpu.st(0).abs(); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x4d5708u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if cpu.zf { pc = 0x4836ec; continue; }
  pc = 0x48369c; continue;
 }
 0x48369c => {
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.ecx = v; }
  { let v = cpu.st(0) - cpu.rf32(0x5cu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.set_st(0, v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.ecx = v; }
  { let v = cpu.st(0).abs(); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x4d5708u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if cpu.zf { pc = 0x4836ec; continue; }
  pc = 0x4836bb; continue;
 }
 0x4836bb => {
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x60u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(0).abs(); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x4d5708u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if cpu.zf { pc = 0x4836ec; continue; }
  pc = 0x4836d0; continue;
 }
 0x4836d0 => {
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  pc = 0x4836ec; continue;
 }
 0x4836ec => {
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.edx, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x483676; continue; }
  pc = 0x4836f5; continue;
 }
 0x4836f5 => {
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x2u32); }
  { let v: u32 = cpu.eax; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { pc = 0x483643; continue; }
  pc = 0x483707; continue;
 }
 0x483707 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.ebp.wrapping_add(0x2cu32); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.edx); }
  { let v: u32 = cpu.ebp; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { pc = 0x48357b; continue; }
  pc = 0x483723; continue;
 }
 0x483723 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  pc = 0x483727; continue;
 }
 0x483727 => {
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { cpu.sub32(cpu.ebp, 0x2u32); }
  { let v: u32 = cpu.ebp; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { pc = 0x483533; continue; }
  pc = 0x483735; continue;
 }
 0x483735 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  pc = 0x48373b; continue;
 }
 0x48373b => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x483749; continue; }
  pc = 0x48373f; continue;
 }
 0x48373f => {
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  pc = 0x483755; continue;
 }
 0x483749 => {
  { let v: u32 = 0x0u32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  pc = 0x483755; continue;
 }
 0x483755 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x48375c); f_004833b0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x48395e; continue; }
  pc = 0x483767; continue;
 }
 0x483767 => {
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x48395e; continue; }
  pc = 0x48377c; continue;
 }
 0x48377c => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  pc = 0x483782; continue;
 }
 0x483782 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x483790; continue; }
  pc = 0x483786; continue;
 }
 0x483786 => {
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.esi)); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.imul2_32(cpu.ebp, cpu.r32(0x48u32.wrapping_add(cpu.esi))); cpu.ebp = v; }
  pc = 0x483792; continue;
 }
 0x483790 => {
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  pc = 0x483792; continue;
 }
 0x483792 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x483799); f_00483320(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x483848; continue; }
  pc = 0x4837a4; continue;
 }
 0x4837a4 => {
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x483844; continue; }
  pc = 0x4837b5; continue;
 }
 0x4837b5 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebp).wrapping_add(cpu.ebp.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebp).wrapping_add(cpu.edx.wrapping_mul(2)); cpu.eax = v; }
  { let v: u32 = 0x88u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.edx = v; }
  pc = 0x4837c4; continue;
 }
 0x4837c4 => {
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.imul2_32(cpu.ecx, cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = 0xau32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0x2u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0xfffffffcu32.wrapping_add(cpu.edx)); cpu.set_st(0, v); }
  { let v = cpu.st(0).abs(); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x4d5708u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if cpu.zf { pc = 0x483838; continue; }
  pc = 0x4837f1; continue;
 }
 0x4837f1 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.ecx = v; }
  { let v = cpu.rf32(0x5cu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x0u32.wrapping_add(cpu.edx)); cpu.set_st(0, v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.ecx = v; }
  { let v = cpu.st(0).abs(); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x4d5708u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if cpu.zf { pc = 0x483838; continue; }
  pc = 0x48380f; continue;
 }
 0x48380f => {
  { let v = cpu.rf32(0x60u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x4u32.wrapping_add(cpu.edx)); cpu.set_st(0, v); }
  { let v = cpu.st(0).abs(); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x4d5708u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if cpu.zf { pc = 0x483838; continue; }
  pc = 0x483824; continue;
 }
 0x483824 => {
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebp.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ebx.wrapping_mul(4)), v); }
  pc = 0x483838; continue;
 }
 0x483838 => {
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x2cu32); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.ebx, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x4837c4; continue; }
  pc = 0x483844; continue;
 }
 0x483844 => {
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  pc = 0x483848; continue;
 }
 0x483848 => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0x2u32); }
  { let v: u32 = cpu.ebx; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { pc = 0x483782; continue; }
  pc = 0x483856; continue;
 }
 0x483856 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  pc = 0x48385c; continue;
 }
 0x48385c => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x483866; continue; }
  pc = 0x483860; continue;
 }
 0x483860 => {
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esi)); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  pc = 0x483868; continue;
 }
 0x483866 => {
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  pc = 0x483868; continue;
 }
 0x483868 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x483873); f_004833b0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x483933; continue; }
  pc = 0x48387e; continue;
 }
 0x48387e => {
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x483933; continue; }
  pc = 0x48388f; continue;
 }
 0x48388f => {
  pc = 0x483895; continue;
 }
 0x483891 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  pc = 0x483895; continue;
 }
 0x483895 => {
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, cpu.r32(0x10u32.wrapping_add(cpu.esp))); cpu.eax = v; }
  { let v: u32 = cpu.imul2_32(cpu.edx, cpu.r32(0x48u32.wrapping_add(cpu.esi))); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = 0xau32.wrapping_add(cpu.edx).wrapping_add(cpu.edx.wrapping_mul(4)); cpu.ebp = v; }
  { let v: u32 = 0xau32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0x2u32.wrapping_add(cpu.edx).wrapping_add(cpu.ebp.wrapping_mul(2)); cpu.ebp = v; }
  { let v: u32 = 0x2u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ebp.wrapping_mul(4))); cpu.set_st(0, v); }
  { let v = cpu.st(0).abs(); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x4d5708u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if cpu.zf { pc = 0x483926; continue; }
  pc = 0x4838d0; continue;
 }
 0x4838d0 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.edx.wrapping_mul(4)); cpu.eax = v; }
  { let v = cpu.rf32(0x5cu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.fpush(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.ecx = v; }
  { let v = cpu.st(0) - cpu.rf32(0x5cu32.wrapping_add(cpu.esi).wrapping_add(cpu.edx.wrapping_mul(4))); cpu.set_st(0, v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.edx.wrapping_mul(4)); cpu.edx = v; }
  { let v = cpu.st(0).abs(); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x4d5708u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if cpu.zf { pc = 0x483926; continue; }
  pc = 0x4838f9; continue;
 }
 0x4838f9 => {
  { let v = cpu.rf32(0x60u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x60u32.wrapping_add(cpu.edx)); cpu.set_st(0, v); }
  { let v = cpu.st(0).abs(); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x4d5708u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if cpu.zf { pc = 0x483926; continue; }
  pc = 0x48390e; continue;
 }
 0x48390e => {
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ebx.wrapping_mul(4)), v); }
  pc = 0x483926; continue;
 }
 0x483926 => {
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.ebx, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x483891; continue; }
  pc = 0x483933; continue;
 }
 0x483933 => {
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x2u32); }
  { let v: u32 = cpu.eax; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { pc = 0x48385c; continue; }
  pc = 0x483945; continue;
 }
 0x483945 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { pc = 0x48377c; continue; }
  pc = 0x48395a; continue;
 }
 0x48395a => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  pc = 0x48395e; continue;
 }
 0x48395e => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0x2u32); }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { pc = 0x48373b; continue; }
  pc = 0x48396c; continue;
 }
 0x48396c => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x483989; continue; }
  pc = 0x483974; continue;
 }
 0x483974 => {
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x2u32; cpu.w32(0x44u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x483986); f_004834a0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x483989; continue;
 }
 0x483989 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x966c1cu32); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x10u32); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.edx); }
  { let v: u32 = cpu.ecx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { pc = 0x4834c8; continue; }
  pc = 0x4839ab; continue;
 }
 0x4839ab => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x1cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00494548(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x494548); }
 let mut pc: u32 = 0x494548;
 loop { match pc {
 0x494524 => {
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.ebx)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf64(0x4d56d0u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x0u32.wrapping_add(cpu.ebx)); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf64(0x4d60d0u32); cpu.set_st(0, v); }
  { let v = cpu.rf64(0x4d5390u32) - cpu.st(0); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x4d5338u32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x494550; continue; }
  pc = 0x494548; continue;
 }
 0x494548 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf32(0x4d5338u32); cpu.fpush(v); }
  pc = 0x494550; continue;
 }
 0x494550 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0xcu32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  cpu.push(0x494563); f_004c22b8(cpu);
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0xcu32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  cpu.push(0x494579); f_004c22b8(cpu);
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0xcu32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  cpu.push(0x494590); f_004c22b8(cpu);
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x2u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xcdacd4u32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x8u32); cpu.ebx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  if (cpu.sf != cpu.of) { pc = 0x494524; continue; }
  pc = 0x4945a9; continue;
 }
 0x4945a9 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x1f44u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004aaf4a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4aaf4a); }
 let mut pc: u32 = 0x4aaf4a;
 loop { match pc {
 0x4aaf4a => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x4aaf59); f_0049a0c0(cpu);
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x4aaf68); f_0049a0c0(cpu);
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004b545b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4b545b); }
 let mut pc: u32 = 0x4b545b;
 loop { match pc {
 0x4b545b => {
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4b5466); f_00436fd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x500a98u32; cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebp); }
  { let v: u32 = cpu.ebp; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x4b54c5; continue; }
  pc = 0x4b5476; continue;
 }
 0x4b5476 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4b5493); f_00441d00(cpu);
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  pc = 0x4b54e2; continue;
 }
 0x4b54c5 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x4b54d2); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x4b54e2; continue;
 }
 0x4b54e2 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = 0x9b0e50u32; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x4b54f5); f_00499090(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x1c8u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x4b5530; continue; }
  pc = 0x4b550b; continue;
 }
 0x4b550b => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebp); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x4b5530; continue; }
  pc = 0x4b551c; continue;
 }
 0x4b551c => {
  { cpu.sub32(cpu.esi, cpu.ebp); }
  if cpu.zf { pc = 0x4b5530; continue; }
  pc = 0x4b5520; continue;
 }
 0x4b5520 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x4b5527); f_004053b0(cpu);
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4b552d); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x4b5530; continue;
 }
 0x4b5530 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebp); }
  if cpu.zf { pc = 0x4b5650; continue; }
  pc = 0x4b553b; continue;
 }
 0x4b553b => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4b5650; continue; }
  pc = 0x4b5547; continue;
 }
 0x4b5547 => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if (cpu.sf != cpu.of) { pc = 0x4b556f; continue; }
  pc = 0x4b554c; continue;
 }
 0x4b554c => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if (cpu.sf == cpu.of) { pc = 0x4b5560; continue; }
  pc = 0x4b5551; continue;
 }
 0x4b5551 => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x4b555d); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x4b5560; continue;
 }
 0x4b5560 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x24u32); cpu.ecx = v; }
  cpu.push(0x4b556b); f_00433730(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x4b5584; continue;
 }
 0x4b556f => {
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4b557c); f_00436fd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x500a98u32; cpu.esi = v; }
  pc = 0x4b5584; continue;
 }
 0x4b5584 => {
  { cpu.sub32(cpu.esi, cpu.ebp); }
  { let v: u32 = cpu.ebp; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x4b55db; continue; }
  pc = 0x4b558c; continue;
 }
 0x4b558c => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x2cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4b55a9); f_00441d00(cpu);
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  pc = 0x4b55f8; continue;
 }
 0x4b55db => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x30u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x4b55e8); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x4b55f8; continue;
 }
 0x4b55f8 => {
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = 0x9b0e50u32; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x1u32; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x4b560f); f_00499090(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x1d4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x4b565c; continue; }
  pc = 0x4b5625; continue;
 }
 0x4b5625 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebp); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x4b564a; continue; }
  pc = 0x4b5636; continue;
 }
 0x4b5636 => {
  { cpu.sub32(cpu.esi, cpu.ebp); }
  if cpu.zf { pc = 0x4b564a; continue; }
  pc = 0x4b563a; continue;
 }
 0x4b563a => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x4b5641); f_004053b0(cpu);
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4b5647); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x4b564a; continue;
 }
 0x4b564a => {
  { let v: u32 = cpu.ebp; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  pc = 0x4b565c; continue;
 }
 0x4b5650 => {
  { let v: u32 = cpu.r32(0x1c8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1d4u32.wrapping_add(cpu.edi), v); }
  pc = 0x4b565c; continue;
 }
 0x4b565c => {
  { let v: u32 = cpu.r32(0x1c8u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x9b21c0u32); cpu.push(0x4b566c); cpu.call(t);
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x174u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = 0x0u8; cpu.w8(0x160u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c1c99(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c1c99); }
 let mut pc: u32 = 0x4c1c99;
 loop { match pc {
 0x4c1c99 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u8 = cpu.and8((cpu.eax as u8), 0xfdu8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c1df7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c1df7); }
 let mut pc: u32 = 0x4c1df7;
 loop { match pc {
 0x4c1df7 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x4c1e14; continue; }
  pc = 0x4c1dfd; continue;
 }
 0x4c1dfd => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  pc = 0x4c1e1d; continue;
 }
 0x4c1e14 => {
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  pc = 0x4c1e1d; continue;
 }
 0x4c1e1d => {
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c1f30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c1f30); }
 let mut pc: u32 = 0x4c1f30;
 loop { match pc {
 0x4c1f30 => {
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c4c44(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c4c44); }
 let mut pc: u32 = 0x4c4c44;
 loop { match pc {
 0x4c4bec => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x4c4c00; continue; }
  pc = 0x4c4bf3; continue;
 }
 0x4c4bf3 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x4c4c02; continue; }
  pc = 0x4c4bfd; continue;
 }
 0x4c4bfd => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4c4bf3; continue; }
  pc = 0x4c4c00; continue;
 }
 0x4c4c00 => {
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x4c4c02; continue;
 }
 0x4c4c02 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c4c0a => {
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c4c14 => {
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if cpu.zf { pc = 0x4c4bec; continue; }
  pc = 0x4c4c1c; continue;
 }
 0x4c4c1c => {
  { let v: u32 = 0x7efefeffu32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax ^ cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { cpu.and32(cpu.eax, 0x81010100u32); }
  if cpu.zf { pc = 0x4c4c14; continue; }
  pc = 0x4c4c36; continue;
 }
 0x4c4c36 => {
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x4c4c0a; continue; }
  pc = 0x4c4c3a; continue;
 }
 0x4c4c3a => {
  { cpu.and8(((cpu.edx >> 8) as u8), ((cpu.edx >> 8) as u8)); }
  if cpu.zf { pc = 0x4c4c68; continue; }
  pc = 0x4c4c3e; continue;
 }
 0x4c4c3e => {
  { cpu.and32(cpu.edx, 0xff0000u32); }
  pc = 0x4c4c44; continue;
 }
 0x4c4c44 => {
  if cpu.zf { pc = 0x4c4c58; continue; }
  pc = 0x4c4c46; continue;
 }
 0x4c4c46 => {
  { cpu.and32(cpu.edx, 0xff000000u32); }
  if !cpu.zf { pc = 0x4c4c14; continue; }
  pc = 0x4c4c4e; continue;
 }
 0x4c4c4e => {
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c4c58 => {
  { let v: u16 = (cpu.edx as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.xor32(cpu.edx, cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c4c68 => {
  { let v: u16 = (cpu.edx as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c4d5c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c4d5c); }
 let mut pc: u32 = 0x4c4d5c;
 loop { match pc {
 0x4c4d5c => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffff98u32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x4c4d6d); f_004cb14b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c59ba(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c59ba); }
 let mut pc: u32 = 0x4c59ba;
 loop { match pc {
 0x4c59ba => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d6968u32; cpu.push(v); }
  { let v = 0x4c69c4u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x4c59e9); f_004c5953(cpu);
  { cpu.sub32(cpu.r32(0x60u32.wrapping_add(cpu.eax)), cpu.esi); }
  if cpu.zf { pc = 0x4c5a0d; continue; }
  pc = 0x4c59ee; continue;
 }
 0x4c59ee => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x4c59fa); f_004c5953(cpu);
  let t = cpu.r32(0x60u32.wrapping_add(cpu.eax)); cpu.push(0x4c59fd); cpu.call(t);
  { let v: u32 = cpu.esi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c5a0d; continue;
 }
 0x4c5a0d => {
  { let v: u32 = cpu.or32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x4c5a16); f_004c5a16(cpu);
  f_004c5a16(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
