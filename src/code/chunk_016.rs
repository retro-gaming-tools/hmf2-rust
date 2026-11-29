#![allow(warnings)]
use recomp_runtime::Cpu;
use super::*;

pub fn f_004d2011(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2011); }
 let mut pc: u32 = 0x4d2011;
 loop { match pc {
 0x4d2011 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d201a); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d201c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d201c); }
 let mut pc: u32 = 0x4d201c;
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
 0x4d201c => {
  { let v: u32 = 0x4d9168u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2030(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2030); }
 let mut pc: u32 = 0x4d2030;
 loop { match pc {
 0x4d2030 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_00424820(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2038(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2038); }
 let mut pc: u32 = 0x4d2038;
 loop { match pc {
 0x4d2038 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_004a4940(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2040(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2040); }
 let mut pc: u32 = 0x4d2040;
 loop { match pc {
 0x4d2040 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x30u32); cpu.ecx = v; }
  f_004a4940(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d204b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d204b); }
 let mut pc: u32 = 0x4d204b;
 loop { match pc {
 0x4d204b => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d2054); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2056(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2056); }
 let mut pc: u32 = 0x4d2056;
 loop { match pc {
 0x4d2056 => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d205f); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2061(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2061); }
 let mut pc: u32 = 0x4d2061;
 loop { match pc {
 0x4d2061 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d206a); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d206c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d206c); }
 let mut pc: u32 = 0x4d206c;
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
 0x4d206c => {
  { let v: u32 = 0x4d91b8u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2080(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2080); }
 let mut pc: u32 = 0x4d2080;
 loop { match pc {
 0x4d2080 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_00424820(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2088(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2088); }
 let mut pc: u32 = 0x4d2088;
 loop { match pc {
 0x4d2088 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_004a4940(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2090(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2090); }
 let mut pc: u32 = 0x4d2090;
 loop { match pc {
 0x4d2090 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x30u32); cpu.ecx = v; }
  f_004a4940(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d209b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d209b); }
 let mut pc: u32 = 0x4d209b;
 loop { match pc {
 0x4d209b => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d20a4); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d20a6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d20a6); }
 let mut pc: u32 = 0x4d20a6;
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
 0x4d20a6 => {
  { let v: u32 = 0x4d9208u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d20b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d20b0); }
 let mut pc: u32 = 0x4d20b0;
 loop { match pc {
 0x4d20b0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_00424820(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d20b8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d20b8); }
 let mut pc: u32 = 0x4d20b8;
 loop { match pc {
 0x4d20b8 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_004a4940(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d20c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d20c0); }
 let mut pc: u32 = 0x4d20c0;
 loop { match pc {
 0x4d20c0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x30u32); cpu.ecx = v; }
  f_004a4940(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d20cb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d20cb); }
 let mut pc: u32 = 0x4d20cb;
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
 0x4d20cb => {
  { let v: u32 = 0x4d9248u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d20e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d20e0); }
 let mut pc: u32 = 0x4d20e0;
 loop { match pc {
 0x4d20e0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_00424820(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d20e8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d20e8); }
 let mut pc: u32 = 0x4d20e8;
 loop { match pc {
 0x4d20e8 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_004a4940(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d20f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d20f0); }
 let mut pc: u32 = 0x4d20f0;
 loop { match pc {
 0x4d20f0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x30u32); cpu.ecx = v; }
  f_004a4940(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d20fb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d20fb); }
 let mut pc: u32 = 0x4d20fb;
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
 0x4d20fb => {
  { let v: u32 = 0x4d9280u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2110(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2110); }
 let mut pc: u32 = 0x4d2110;
 loop { match pc {
 0x4d2110 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_00424820(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2118(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2118); }
 let mut pc: u32 = 0x4d2118;
 loop { match pc {
 0x4d2118 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x30u32); cpu.ecx = v; }
  f_004a4940(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2123(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2123); }
 let mut pc: u32 = 0x4d2123;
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
 0x4d2123 => {
  { let v: u32 = 0x4d92b8u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2130(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2130); }
 let mut pc: u32 = 0x4d2130;
 loop { match pc {
 0x4d2130 => {
  { let v: u32 = 0xfffffe90u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d213b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d213b); }
 let mut pc: u32 = 0x4d213b;
 loop { match pc {
 0x4d213b => {
  { let v: u32 = 0xfffffe84u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2146(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2146); }
 let mut pc: u32 = 0x4d2146;
 loop { match pc {
 0x4d2146 => {
  { let v: u32 = 0xfffffe9cu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2151(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2151); }
 let mut pc: u32 = 0x4d2151;
 loop { match pc {
 0x4d2151 => {
  { let v: u32 = 0xfffffeb0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_00424820(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d215c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d215c); }
 let mut pc: u32 = 0x4d215c;
 loop { match pc {
 0x4d215c => {
  { let v: u32 = 0xfffffeb0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_00437380(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2167(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2167); }
 let mut pc: u32 = 0x4d2167;
 loop { match pc {
 0x4d2167 => {
  { let v: u32 = 0xfffffea0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_00438370(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2172(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2172); }
 let mut pc: u32 = 0x4d2172;
 loop { match pc {
 0x4d2172 => {
  { let v: u32 = 0xfffffe88u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d217d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d217d); }
 let mut pc: u32 = 0x4d217d;
 loop { match pc {
 0x4d217d => {
  { let v: u32 = cpu.r32(0xfffffeacu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d2189); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d218b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d218b); }
 let mut pc: u32 = 0x4d218b;
 loop { match pc {
 0x4d218b => {
  { let v: u32 = cpu.r32(0xfffffeacu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d2197); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2199(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2199); }
 let mut pc: u32 = 0x4d2199;
 loop { match pc {
 0x4d2199 => {
  { let v: u32 = cpu.r32(0xfffffeacu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d21a5); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d21a7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d21a7); }
 let mut pc: u32 = 0x4d21a7;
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
 0x4d21a7 => {
  { let v: u32 = 0x4d92e8u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d21c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d21c0); }
 let mut pc: u32 = 0x4d21c0;
 loop { match pc {
 0x4d21c0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d21c9); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d21cb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d21cb); }
 let mut pc: u32 = 0x4d21cb;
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
 0x4d21cb => {
  { let v: u32 = 0x4d9358u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d21e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d21e0); }
 let mut pc: u32 = 0x4d21e0;
 loop { match pc {
 0x4d21e0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_00424820(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d21e8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d21e8); }
 let mut pc: u32 = 0x4d21e8;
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
 0x4d21e8 => {
  { let v: u32 = 0x4d9380u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2200(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2200); }
 let mut pc: u32 = 0x4d2200;
 loop { match pc {
 0x4d2200 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_00424820(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2208(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2208); }
 let mut pc: u32 = 0x4d2208;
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
 0x4d2208 => {
  { let v: u32 = 0x4d93a8u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2220(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2220); }
 let mut pc: u32 = 0x4d2220;
 loop { match pc {
 0x4d2220 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_00424820(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2228(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2228); }
 let mut pc: u32 = 0x4d2228;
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
 0x4d2228 => {
  { let v: u32 = 0x4d93d0u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2240(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2240); }
 let mut pc: u32 = 0x4d2240;
 loop { match pc {
 0x4d2240 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d2249); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d224b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d224b); }
 let mut pc: u32 = 0x4d224b;
 loop { match pc {
 0x4d224b => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d2254); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2256(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2256); }
 let mut pc: u32 = 0x4d2256;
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
 0x4d2256 => {
  { let v: u32 = 0x4d93f8u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2260(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2260); }
 let mut pc: u32 = 0x4d2260;
 loop { match pc {
 0x4d2260 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d2269); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d226b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d226b); }
 let mut pc: u32 = 0x4d226b;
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
 0x4d226b => {
  { let v: u32 = 0x4d9428u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2280(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2280); }
 let mut pc: u32 = 0x4d2280;
 loop { match pc {
 0x48bb00 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.esi)), 0x0u8); }
  if cpu.zf { pc = 0x48bb18; continue; }
  pc = 0x48bb08; continue;
 }
 0x48bb08 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0xcdbd1cu32); cpu.push(0x48bb12); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x48bb18; continue;
 }
 0x48bb18 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d2280 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x48bb00; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2288(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2288); }
 let mut pc: u32 = 0x4d2288;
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
 0x4d2288 => {
  { let v: u32 = 0x4d9450u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d22a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d22a0); }
 let mut pc: u32 = 0x4d22a0;
 loop { match pc {
 0x4d22a0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d22a9); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d22ab(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d22ab); }
 let mut pc: u32 = 0x4d22ab;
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
 0x4d22ab => {
  { let v: u32 = 0x4d9478u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d22c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d22c0); }
 let mut pc: u32 = 0x4d22c0;
 loop { match pc {
 0x4d22c0 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049d760(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d22c8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d22c8); }
 let mut pc: u32 = 0x4d22c8;
 loop { match pc {
 0x4d22c8 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_004a4940(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d22d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d22d0); }
 let mut pc: u32 = 0x4d22d0;
 loop { match pc {
 0x4d22d0 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x16cu32); cpu.ecx = v; }
  f_004a4940(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d22de(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d22de); }
 let mut pc: u32 = 0x4d22de;
 loop { match pc {
 0x4d22de => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_004a4940(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d22e6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d22e6); }
 let mut pc: u32 = 0x4d22e6;
 loop { match pc {
 0x4d22e6 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x17cu32); cpu.ecx = v; }
  f_004a4940(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d22f4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d22f4); }
 let mut pc: u32 = 0x4d22f4;
 loop { match pc {
 0x4d22f4 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x198u32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2302(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2302); }
 let mut pc: u32 = 0x4d2302;
 loop { match pc {
 0x4d2302 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x1a0u32); cpu.ecx = v; }
  f_0049a160(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2310(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2310); }
 let mut pc: u32 = 0x4d2310;
 loop { match pc {
 0x4d2310 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x1b4u32); cpu.ecx = v; }
  f_0049a160(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d231e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d231e); }
 let mut pc: u32 = 0x4d231e;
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
 0x4d231e => {
  { let v: u32 = 0x4d94a0u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2330(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2330); }
 let mut pc: u32 = 0x4d2330;
 loop { match pc {
 0x4d2330 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049d760(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2338(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2338); }
 let mut pc: u32 = 0x4d2338;
 loop { match pc {
 0x4d2338 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x16cu32); cpu.ecx = v; }
  f_004a4940(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2346(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2346); }
 let mut pc: u32 = 0x4d2346;
 loop { match pc {
 0x4d2346 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x17cu32); cpu.ecx = v; }
  f_004a4940(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2354(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2354); }
 let mut pc: u32 = 0x4d2354;
 loop { match pc {
 0x4d2354 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x198u32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2362(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2362); }
 let mut pc: u32 = 0x4d2362;
 loop { match pc {
 0x4d2362 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x1a0u32); cpu.ecx = v; }
  f_0049a160(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2370(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2370); }
 let mut pc: u32 = 0x4d2370;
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
 0x4d2370 => {
  { let v: u32 = 0x4d9500u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2380(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2380); }
 let mut pc: u32 = 0x4d2380;
 loop { match pc {
 0x4d2380 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d2389); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d238b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d238b); }
 let mut pc: u32 = 0x4d238b;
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
 0x4d238b => {
  { let v: u32 = 0x4d9548u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d23a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d23a0); }
 let mut pc: u32 = 0x4d23a0;
 loop { match pc {
 0x4d23a0 => {
  { let v: u32 = cpu.r32(0xffffffa8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d23a9); f_00434280(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d23ab(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d23ab); }
 let mut pc: u32 = 0x4d23ab;
 loop { match pc {
 0x4d23ab => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d23b4); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d23b6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d23b6); }
 let mut pc: u32 = 0x4d23b6;
 loop { match pc {
 0x4d23b6 => {
  { let v: u32 = 0xffffffacu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_00424820(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d23be(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d23be); }
 let mut pc: u32 = 0x4d23be;
 loop { match pc {
 0x4d23be => {
  { let v: u32 = 0xffffffb8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d23c6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d23c6); }
 let mut pc: u32 = 0x4d23c6;
 loop { match pc {
 0x4d23c6 => {
  { let v: u32 = 0xffffffacu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_00407ab0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d23ce(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d23ce); }
 let mut pc: u32 = 0x4d23ce;
 loop { match pc {
 0x4d23ce => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d23d7); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d23d9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d23d9); }
 let mut pc: u32 = 0x4d23d9;
 loop { match pc {
 0x4d23d9 => {
  { let v: u32 = 0xffffffacu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_00424820(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d23e1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d23e1); }
 let mut pc: u32 = 0x4d23e1;
 loop { match pc {
 0x4d23e1 => {
  { let v: u32 = 0xffffffb8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d23e9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d23e9); }
 let mut pc: u32 = 0x4d23e9;
 loop { match pc {
 0x4d23e9 => {
  { let v: u32 = 0xffffffacu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_00407ab0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d23f1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d23f1); }
 let mut pc: u32 = 0x4d23f1;
 loop { match pc {
 0x4d23f1 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d23fa); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d23fc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d23fc); }
 let mut pc: u32 = 0x4d23fc;
 loop { match pc {
 0x4d23fc => {
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_00424820(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2404(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2404); }
 let mut pc: u32 = 0x4d2404;
 loop { match pc {
 0x4d2404 => {
  { let v: u32 = 0xffffffdcu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d240c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d240c); }
 let mut pc: u32 = 0x4d240c;
 loop { match pc {
 0x4d240c => {
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_00407ab0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2414(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2414); }
 let mut pc: u32 = 0x4d2414;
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
 0x4d2414 => {
  { let v: u32 = 0x4d9570u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2420(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2420); }
 let mut pc: u32 = 0x4d2420;
 loop { match pc {
 0x4d2420 => {
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_004a4940(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2428(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2428); }
 let mut pc: u32 = 0x4d2428;
 loop { match pc {
 0x4d2428 => {
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_004a4940(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2430(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2430); }
 let mut pc: u32 = 0x4d2430;
 loop { match pc {
 0x4d2430 => {
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_004a4940(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2438(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2438); }
 let mut pc: u32 = 0x4d2438;
 loop { match pc {
 0x4d2438 => {
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_004a4940(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2440(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2440); }
 let mut pc: u32 = 0x4d2440;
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
 0x4d2440 => {
  { let v: u32 = 0x4d95f8u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2450(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2450); }
 let mut pc: u32 = 0x4d2450;
 loop { match pc {
 0x4d2450 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2458(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2458); }
 let mut pc: u32 = 0x4d2458;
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
 0x4d2458 => {
  { let v: u32 = 0x4d9638u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2470(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2470); }
 let mut pc: u32 = 0x4d2470;
 loop { match pc {
 0x4d2470 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d2479); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d247b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d247b); }
 let mut pc: u32 = 0x4d247b;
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
 0x4d247b => {
  { let v: u32 = 0x4d9660u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2490(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2490); }
 let mut pc: u32 = 0x4d2490;
 loop { match pc {
 0x4d2490 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d2499); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d249b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d249b); }
 let mut pc: u32 = 0x4d249b;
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
 0x4d249b => {
  { let v: u32 = 0x4d9688u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d24b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d24b0); }
 let mut pc: u32 = 0x4d24b0;
 loop { match pc {
 0x4d24b0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d24b9); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d24bb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d24bb); }
 let mut pc: u32 = 0x4d24bb;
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
 0x4d24bb => {
  { let v: u32 = 0x4d96b0u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d24d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d24d0); }
 let mut pc: u32 = 0x4d24d0;
 loop { match pc {
 0x4d24d0 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d24d8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d24d8); }
 let mut pc: u32 = 0x4d24d8;
 loop { match pc {
 0x4d24d8 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d24e1); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d24e3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d24e3); }
 let mut pc: u32 = 0x4d24e3;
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
 0x4d24e3 => {
  { let v: u32 = 0x4d96d8u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d24f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d24f0); }
 let mut pc: u32 = 0x4d24f0;
 loop { match pc {
 0x4d24f0 => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d24f8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d24f8); }
 let mut pc: u32 = 0x4d24f8;
 loop { match pc {
 0x4d24f8 => {
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2500(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2500); }
 let mut pc: u32 = 0x4d2500;
 loop { match pc {
 0x4d2500 => {
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2508(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2508); }
 let mut pc: u32 = 0x4d2508;
 loop { match pc {
 0x4d2508 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x1u32; cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4d251e; continue; }
  pc = 0x4d2516; continue;
 }
 0x4d2516 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 0x4d251e => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d251f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d251f); }
 let mut pc: u32 = 0x4d251f;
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
 0x4d251f => {
  { let v: u32 = 0x4d9708u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2530(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2530); }
 let mut pc: u32 = 0x4d2530;
 loop { match pc {
 0x4d2530 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2538(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2538); }
 let mut pc: u32 = 0x4d2538;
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
 0x4d2538 => {
  { let v: u32 = 0x4d9748u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2550(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2550); }
 let mut pc: u32 = 0x4d2550;
 loop { match pc {
 0x4d2550 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d2559); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d255b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d255b); }
 let mut pc: u32 = 0x4d255b;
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
 0x4d255b => {
  { let v: u32 = 0x4d9770u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2570(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2570); }
 let mut pc: u32 = 0x4d2570;
 loop { match pc {
 0x4d2570 => {
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2578(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2578); }
 let mut pc: u32 = 0x4d2578;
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
 0x4d2578 => {
  { let v: u32 = 0x4d9798u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2590(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2590); }
 let mut pc: u32 = 0x4d2590;
 loop { match pc {
 0x4d2590 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2598(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2598); }
 let mut pc: u32 = 0x4d2598;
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
 0x4d2598 => {
  { let v: u32 = 0x4d97c0u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d25b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d25b0); }
 let mut pc: u32 = 0x4d25b0;
 loop { match pc {
 0x4d25b0 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d25b8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d25b8); }
 let mut pc: u32 = 0x4d25b8;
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
 0x4d25b8 => {
  { let v: u32 = 0x4d97e8u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d25d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d25d0); }
 let mut pc: u32 = 0x4d25d0;
 loop { match pc {
 0x4d25d0 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d25d8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d25d8); }
 let mut pc: u32 = 0x4d25d8;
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
 0x4d25d8 => {
  { let v: u32 = 0x4d9810u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d25f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d25f0); }
 let mut pc: u32 = 0x4d25f0;
 loop { match pc {
 0x4d25f0 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d25f8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d25f8); }
 let mut pc: u32 = 0x4d25f8;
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
 0x4d25f8 => {
  { let v: u32 = 0x4d9838u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2610(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2610); }
 let mut pc: u32 = 0x4d2610;
 loop { match pc {
 0x4d2610 => {
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2618(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2618); }
 let mut pc: u32 = 0x4d2618;
 loop { match pc {
 0x4d2618 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2620(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2620); }
 let mut pc: u32 = 0x4d2620;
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
 0x4d2620 => {
  { let v: u32 = 0x4d9860u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2630(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2630); }
 let mut pc: u32 = 0x4d2630;
 loop { match pc {
 0x4d2630 => {
  { let v: u32 = cpu.r32(0xffffff90u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_00437a70(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2638(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2638); }
 let mut pc: u32 = 0x4d2638;
 loop { match pc {
 0x4d2638 => {
  { let v: u32 = cpu.r32(0xffffff90u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0041add0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2640(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2640); }
 let mut pc: u32 = 0x4d2640;
 loop { match pc {
 0x4d2640 => {
  { let v: u32 = cpu.r32(0xffffff90u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xd4u32); cpu.ecx = v; }
  f_0049a160(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d264e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d264e); }
 let mut pc: u32 = 0x4d264e;
 loop { match pc {
 0x4d264e => {
  { let v: u32 = cpu.r32(0xffffff90u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xe0u32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d265c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d265c); }
 let mut pc: u32 = 0x4d265c;
 loop { match pc {
 0x4d265c => {
  { let v: u32 = cpu.r32(0xffffff90u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xe8u32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d266a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d266a); }
 let mut pc: u32 = 0x4d266a;
 loop { match pc {
 0x4d266a => {
  { let v: u32 = cpu.r32(0xffffff90u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xecu32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2678(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2678); }
 let mut pc: u32 = 0x4d2678;
 loop { match pc {
 0x4d2678 => {
  { let v: u32 = cpu.r32(0xffffff90u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xf0u32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2686(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2686); }
 let mut pc: u32 = 0x4d2686;
 loop { match pc {
 0x4d2686 => {
  { let v: u32 = cpu.r32(0xffffff90u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xf4u32); cpu.ecx = v; }
  f_0049a160(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2694(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2694); }
 let mut pc: u32 = 0x4d2694;
 loop { match pc {
 0x4d2694 => {
  { let v: u32 = cpu.r32(0xffffff90u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x100u32); cpu.ecx = v; }
  f_0049a160(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d26a2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d26a2); }
 let mut pc: u32 = 0x4d26a2;
 loop { match pc {
 0x4d26a2 => {
  { let v: u32 = cpu.r32(0xffffff90u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x10cu32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d26b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d26b0); }
 let mut pc: u32 = 0x4d26b0;
 loop { match pc {
 0x4d26b0 => {
  { let v: u32 = cpu.r32(0xffffff90u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x144u32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d26be(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d26be); }
 let mut pc: u32 = 0x4d26be;
 loop { match pc {
 0x4d26be => {
  { let v: u32 = cpu.r32(0xffffff90u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x148u32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d26cc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d26cc); }
 let mut pc: u32 = 0x4d26cc;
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
 0x4d26cc => {
  { let v: u32 = 0x4d9890u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d26e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d26e0); }
 let mut pc: u32 = 0x4d26e0;
 loop { match pc {
 0x4d26e0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0041add0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d26e8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d26e8); }
 let mut pc: u32 = 0x4d26e8;
 loop { match pc {
 0x4d26e8 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xd4u32); cpu.ecx = v; }
  f_0049a160(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d26f6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d26f6); }
 let mut pc: u32 = 0x4d26f6;
 loop { match pc {
 0x4d26f6 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xe0u32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2704(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2704); }
 let mut pc: u32 = 0x4d2704;
 loop { match pc {
 0x4d2704 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xe8u32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2712(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2712); }
 let mut pc: u32 = 0x4d2712;
 loop { match pc {
 0x4d2712 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xecu32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2720(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2720); }
 let mut pc: u32 = 0x4d2720;
 loop { match pc {
 0x4d2720 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xf0u32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d272e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d272e); }
 let mut pc: u32 = 0x4d272e;
 loop { match pc {
 0x4d272e => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xf4u32); cpu.ecx = v; }
  f_0049a160(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d273c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d273c); }
 let mut pc: u32 = 0x4d273c;
 loop { match pc {
 0x4d273c => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x100u32); cpu.ecx = v; }
  f_0049a160(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d274a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d274a); }
 let mut pc: u32 = 0x4d274a;
 loop { match pc {
 0x4d274a => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x10cu32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2758(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2758); }
 let mut pc: u32 = 0x4d2758;
 loop { match pc {
 0x4d2758 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x144u32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2766(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2766); }
 let mut pc: u32 = 0x4d2766;
 loop { match pc {
 0x4d2766 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x148u32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2774(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2774); }
 let mut pc: u32 = 0x4d2774;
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
 0x4d2774 => {
  { let v: u32 = 0x4d9910u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2780(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2780); }
 let mut pc: u32 = 0x4d2780;
 loop { match pc {
 0x4d2780 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2788(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2788); }
 let mut pc: u32 = 0x4d2788;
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
 0x4d2788 => {
  { let v: u32 = 0x4d9988u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d27a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d27a0); }
 let mut pc: u32 = 0x4d27a0;
 loop { match pc {
 0x4d27a0 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d27a8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d27a8); }
 let mut pc: u32 = 0x4d27a8;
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
 0x4d27a8 => {
  { let v: u32 = 0x4d99b0u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d27c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d27c0); }
 let mut pc: u32 = 0x4d27c0;
 loop { match pc {
 0x4d27c0 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d27c8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d27c8); }
 let mut pc: u32 = 0x4d27c8;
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
 0x4d27c8 => {
  { let v: u32 = 0x4d99d8u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d27e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d27e0); }
 let mut pc: u32 = 0x4d27e0;
 loop { match pc {
 0x4d27e0 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d27e8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d27e8); }
 let mut pc: u32 = 0x4d27e8;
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
 0x4d27e8 => {
  { let v: u32 = 0x4d9a00u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2800(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2800); }
 let mut pc: u32 = 0x4d2800;
 loop { match pc {
 0x4d2800 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d2809); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d280b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d280b); }
 let mut pc: u32 = 0x4d280b;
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
 0x4d280b => {
  { let v: u32 = 0x4d9a28u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2820(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2820); }
 let mut pc: u32 = 0x4d2820;
 loop { match pc {
 0x4d2820 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2828(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2828); }
 let mut pc: u32 = 0x4d2828;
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
 0x4d2828 => {
  { let v: u32 = 0x4d9a50u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2840(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2840); }
 let mut pc: u32 = 0x4d2840;
 loop { match pc {
 0x4d2840 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d2849); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d284b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d284b); }
 let mut pc: u32 = 0x4d284b;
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
 0x4d284b => {
  { let v: u32 = 0x4d9a78u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2860(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2860); }
 let mut pc: u32 = 0x4d2860;
 loop { match pc {
 0x4d2860 => {
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a160(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2868(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2868); }
 let mut pc: u32 = 0x4d2868;
 loop { match pc {
 0x4d2868 => {
  { let v: u32 = 0xffffffdcu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a160(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2870(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2870); }
 let mut pc: u32 = 0x4d2870;
 loop { match pc {
 0x4d2870 => {
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a160(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2878(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2878); }
 let mut pc: u32 = 0x4d2878;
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
 0x4d2878 => {
  { let v: u32 = 0x4d9aa0u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2890(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2890); }
 let mut pc: u32 = 0x4d2890;
 loop { match pc {
 0x4d2890 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d2899); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d289b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d289b); }
 let mut pc: u32 = 0x4d289b;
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
 0x4d289b => {
  { let v: u32 = 0x4d9ad8u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d28b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d28b0); }
 let mut pc: u32 = 0x4d28b0;
 loop { match pc {
 0x4d28b0 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d28b9); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d28bb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d28bb); }
 let mut pc: u32 = 0x4d28bb;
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
 0x4d28bb => {
  { let v: u32 = 0x4d9b00u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d28d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d28d0); }
 let mut pc: u32 = 0x4d28d0;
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
 0x4d28d0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  pc = 0x4a10f0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d28d8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d28d8); }
 let mut pc: u32 = 0x4d28d8;
 loop { match pc {
 0x4d28d8 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d28e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d28e0); }
 let mut pc: u32 = 0x4d28e0;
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
 0x4d28e0 => {
  { let v: u32 = 0x4d9b28u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d28f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d28f0); }
 let mut pc: u32 = 0x4d28f0;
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
 0x4d28f0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  pc = 0x4a10f0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d28f8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d28f8); }
 let mut pc: u32 = 0x4d28f8;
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
 0x4d28f8 => {
  { let v: u32 = 0x4d9b58u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2910(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2910); }
 let mut pc: u32 = 0x4d2910;
 loop { match pc {
 0x4d2910 => {
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2918(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2918); }
 let mut pc: u32 = 0x4d2918;
 loop { match pc {
 0x4d2918 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d2921); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2923(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2923); }
 let mut pc: u32 = 0x4d2923;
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
 0x4d2923 => {
  { let v: u32 = 0x4d9b80u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2930(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2930); }
 let mut pc: u32 = 0x4d2930;
 loop { match pc {
 0x4d2930 => {
  { let v: u32 = cpu.r32(0xffffffd0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d2939); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d293b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d293b); }
 let mut pc: u32 = 0x4d293b;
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
 0x4d293b => {
  { let v: u32 = 0x4d9bb0u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2950(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2950); }
 let mut pc: u32 = 0x4d2950;
 loop { match pc {
 0x4d2950 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2958(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2958); }
 let mut pc: u32 = 0x4d2958;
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
 0x4d2958 => {
  { let v: u32 = 0x4d9bd8u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2970(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2970); }
 let mut pc: u32 = 0x4d2970;
 loop { match pc {
 0x4d2970 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d2979); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d297b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d297b); }
 let mut pc: u32 = 0x4d297b;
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
 0x4d297b => {
  { let v: u32 = 0x4d9c00u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2990(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2990); }
 let mut pc: u32 = 0x4d2990;
 loop { match pc {
 0x4d2990 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d2999); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d299b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d299b); }
 let mut pc: u32 = 0x4d299b;
 loop { match pc {
 0x4d299b => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049d760(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d29a3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d29a3); }
 let mut pc: u32 = 0x4d29a3;
 loop { match pc {
 0x4d29a3 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d29ac); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d29ae(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d29ae); }
 let mut pc: u32 = 0x4d29ae;
 loop { match pc {
 0x4d29ae => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d29b7); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d29b9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d29b9); }
 let mut pc: u32 = 0x4d29b9;
 loop { match pc {
 0x4d29b9 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d29c2); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d29c4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d29c4); }
 let mut pc: u32 = 0x4d29c4;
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
 0x4d29c4 => {
  { let v: u32 = 0x4d9c28u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d29d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d29d0); }
 let mut pc: u32 = 0x4d29d0;
 loop { match pc {
 0x4d29d0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049d760(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d29d8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d29d8); }
 let mut pc: u32 = 0x4d29d8;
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
 0x4d29d8 => {
  { let v: u32 = 0x4d9c70u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d29f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d29f0); }
 let mut pc: u32 = 0x4d29f0;
 loop { match pc {
 0x4d29f0 => {
  { let v: u32 = 0xffffffa4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_00436830(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d29f8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d29f8); }
 let mut pc: u32 = 0x4d29f8;
 loop { match pc {
 0x4d29f8 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d2a01); f_00434280(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2a03(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2a03); }
 let mut pc: u32 = 0x4d2a03;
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
 0x4d2a03 => {
  { let v: u32 = 0x4d9c98u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2a10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2a10); }
 let mut pc: u32 = 0x4d2a10;
 loop { match pc {
 0x4d2a10 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d2a19); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2a1b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2a1b); }
 let mut pc: u32 = 0x4d2a1b;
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
 0x4d2a1b => {
  { let v: u32 = 0x4d9cc8u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2a30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2a30); }
 let mut pc: u32 = 0x4d2a30;
 loop { match pc {
 0x4d2a30 => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_00437a70(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2a38(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2a38); }
 let mut pc: u32 = 0x4d2a38;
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
 0x4d2a38 => {
  { let v: u32 = 0x4d9cf0u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2a50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2a50); }
 let mut pc: u32 = 0x4d2a50;
 loop { match pc {
 0x4d2a50 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_00437a70(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2a58(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2a58); }
 let mut pc: u32 = 0x4d2a58;
 loop { match pc {
 0x4d2a58 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x8u32); cpu.ecx = v; }
  f_0049a160(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2a63(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2a63); }
 let mut pc: u32 = 0x4d2a63;
 loop { match pc {
 0x4a4520 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  pc = 0x4a4523; continue;
 }
 0x4a4523 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4a4539; continue; }
  pc = 0x4a4529; continue;
 }
 0x4a4529 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x4a4534); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x4a4523; continue;
 }
 0x4a4539 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d2a63 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x14u32); cpu.ecx = v; }
  pc = 0x4a4520; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2a6e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2a6e); }
 let mut pc: u32 = 0x4d2a6e;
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
 0x4d2a6e => {
  { let v: u32 = 0x4d9d18u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2a80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2a80); }
 let mut pc: u32 = 0x4d2a80;
 loop { match pc {
 0x4d2a80 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d2a89); f_00434280(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2a8b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2a8b); }
 let mut pc: u32 = 0x4d2a8b;
 loop { match pc {
 0x4d2a8b => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d2a94); f_00434280(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2a96(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2a96); }
 let mut pc: u32 = 0x4d2a96;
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
 0x4d2a96 => {
  { let v: u32 = 0x4d9d50u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2aa0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2aa0); }
 let mut pc: u32 = 0x4d2aa0;
 loop { match pc {
 0x4d2aa0 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2aa8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2aa8); }
 let mut pc: u32 = 0x4d2aa8;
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
 0x4d2aa8 => {
  { let v: u32 = 0x4d9d80u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2ac0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2ac0); }
 let mut pc: u32 = 0x4d2ac0;
 loop { match pc {
 0x4d2ac0 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2ac8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2ac8); }
 let mut pc: u32 = 0x4d2ac8;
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
 0x4d2ac8 => {
  { let v: u32 = 0x4d9da8u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2ae0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2ae0); }
 let mut pc: u32 = 0x4d2ae0;
 loop { match pc {
 0x4d2ae0 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2ae8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2ae8); }
 let mut pc: u32 = 0x4d2ae8;
 loop { match pc {
 0x4d2ae8 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d2af1); f_00434280(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2af3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2af3); }
 let mut pc: u32 = 0x4d2af3;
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
 0x4d2af3 => {
  { let v: u32 = 0x4d9dd0u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2b00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2b00); }
 let mut pc: u32 = 0x4d2b00;
 loop { match pc {
 0x4d2b00 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2b08(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2b08); }
 let mut pc: u32 = 0x4d2b08;
 loop { match pc {
 0x4d2b08 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d2b11); f_00434280(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2b13(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2b13); }
 let mut pc: u32 = 0x4d2b13;
 loop { match pc {
 0x4d2b13 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d2b1c); f_00434280(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2b1e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2b1e); }
 let mut pc: u32 = 0x4d2b1e;
 loop { match pc {
 0x4d2b1e => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d2b27); f_00434280(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2b29(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2b29); }
 let mut pc: u32 = 0x4d2b29;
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
 0x4d2b29 => {
  { let v: u32 = 0x4d9e00u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2b40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2b40); }
 let mut pc: u32 = 0x4d2b40;
 loop { match pc {
 0x4d2b40 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2b48(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2b48); }
 let mut pc: u32 = 0x4d2b48;
 loop { match pc {
 0x4d2b48 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d2b51); f_00434280(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2b53(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2b53); }
 let mut pc: u32 = 0x4d2b53;
 loop { match pc {
 0x4d2b53 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d2b5c); f_00434280(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2b5e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2b5e); }
 let mut pc: u32 = 0x4d2b5e;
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
 0x4d2b5e => {
  { let v: u32 = 0x4d9e40u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2b70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2b70); }
 let mut pc: u32 = 0x4d2b70;
 loop { match pc {
 0x4d2b70 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d2b79); f_00434280(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2b7b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2b7b); }
 let mut pc: u32 = 0x4d2b7b;
 loop { match pc {
 0x4d2b7b => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d2b84); f_00434280(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2b86(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2b86); }
 let mut pc: u32 = 0x4d2b86;
 loop { match pc {
 0x4d2b86 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d2b8f); f_00434280(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2b91(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2b91); }
 let mut pc: u32 = 0x4d2b91;
 loop { match pc {
 0x4d2b91 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d2b9a); f_00434280(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2b9c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2b9c); }
 let mut pc: u32 = 0x4d2b9c;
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
 0x4d2b9c => {
  { let v: u32 = 0x4d9e78u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2bb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2bb0); }
 let mut pc: u32 = 0x4d2bb0;
 loop { match pc {
 0x4d2bb0 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2bb8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2bb8); }
 let mut pc: u32 = 0x4d2bb8;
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
 0x4d2bb8 => {
  { let v: u32 = 0x4d9eb8u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2bd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2bd0); }
 let mut pc: u32 = 0x4d2bd0;
 loop { match pc {
 0x4d2bd0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d2bd9); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2bdb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2bdb); }
 let mut pc: u32 = 0x4d2bdb;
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
 0x4d2bdb => {
  { let v: u32 = 0x4d9ee0u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2bf0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2bf0); }
 let mut pc: u32 = 0x4d2bf0;
 loop { match pc {
 0x4d2bf0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_00437a70(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2bf8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2bf8); }
 let mut pc: u32 = 0x4d2bf8;
 loop { match pc {
 0x4d2bf8 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x10u32); cpu.ecx = v; }
  f_0049a160(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2c03(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2c03); }
 let mut pc: u32 = 0x4d2c03;
 loop { match pc {
 0x4d2c03 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x1cu32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2c0e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2c0e); }
 let mut pc: u32 = 0x4d2c0e;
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
 0x4d2c0e => {
  { let v: u32 = 0x4d9f08u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2c20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2c20); }
 let mut pc: u32 = 0x4d2c20;
 loop { match pc {
 0x4d2c20 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_00437a70(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2c28(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2c28); }
 let mut pc: u32 = 0x4d2c28;
 loop { match pc {
 0x4d2c28 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x10u32); cpu.ecx = v; }
  f_0049a160(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2c33(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2c33); }
 let mut pc: u32 = 0x4d2c33;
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
 0x4d2c33 => {
  { let v: u32 = 0x4d9f40u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2c40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2c40); }
 let mut pc: u32 = 0x4d2c40;
 loop { match pc {
 0x4d2c40 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2c48(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2c48); }
 let mut pc: u32 = 0x4d2c48;
 loop { match pc {
 0x4d2c48 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_00437a70(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2c50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2c50); }
 let mut pc: u32 = 0x4d2c50;
 loop { match pc {
 0x4d2c50 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x10u32); cpu.ecx = v; }
  f_0049a160(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2c5b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2c5b); }
 let mut pc: u32 = 0x4d2c5b;
 loop { match pc {
 0x4d2c5b => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x1cu32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2c66(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2c66); }
 let mut pc: u32 = 0x4d2c66;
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
 0x4d2c66 => {
  { let v: u32 = 0x4d9f70u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2c70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2c70); }
 let mut pc: u32 = 0x4d2c70;
 loop { match pc {
 0x4d2c70 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d2c79); f_00434280(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2c7b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2c7b); }
 let mut pc: u32 = 0x4d2c7b;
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
 0x4d2c7b => {
  { let v: u32 = 0x4d9fb0u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2c90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2c90); }
 let mut pc: u32 = 0x4d2c90;
 loop { match pc {
 0x4d2c90 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2c98(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2c98); }
 let mut pc: u32 = 0x4d2c98;
 loop { match pc {
 0x4d2c98 => {
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2ca0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2ca0); }
 let mut pc: u32 = 0x4d2ca0;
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
 0x4d2ca0 => {
  { let v: u32 = 0x4d9fd8u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2cb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2cb0); }
 let mut pc: u32 = 0x4d2cb0;
 loop { match pc {
 0x4d2cb0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d2cb9); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2cbb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2cbb); }
 let mut pc: u32 = 0x4d2cbb;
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
 0x4d2cbb => {
  { let v: u32 = 0x4da008u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2cd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2cd0); }
 let mut pc: u32 = 0x4d2cd0;
 loop { match pc {
 0x4d2cd0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d2cd9); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2cdb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2cdb); }
 let mut pc: u32 = 0x4d2cdb;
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
 0x4d2cdb => {
  { let v: u32 = 0x4da030u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2cf0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2cf0); }
 let mut pc: u32 = 0x4d2cf0;
 loop { match pc {
 0x4d2cf0 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049d760(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2cf8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2cf8); }
 let mut pc: u32 = 0x4d2cf8;
 loop { match pc {
 0x4d2cf8 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d2d01); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2d03(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2d03); }
 let mut pc: u32 = 0x4d2d03;
 loop { match pc {
 0x4d2d03 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d2d0c); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2d0e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2d0e); }
 let mut pc: u32 = 0x4d2d0e;
 loop { match pc {
 0x4d2d0e => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d2d17); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2d19(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2d19); }
 let mut pc: u32 = 0x4d2d19;
 loop { match pc {
 0x4d2d19 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_004a1580(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2d21(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2d21); }
 let mut pc: u32 = 0x4d2d21;
 loop { match pc {
 0x4d2d21 => {
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_004a4940(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2d29(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2d29); }
 let mut pc: u32 = 0x4d2d29;
 loop { match pc {
 0x4d2d29 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x1b0u32); cpu.ecx = v; }
  f_004a4940(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2d37(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2d37); }
 let mut pc: u32 = 0x4d2d37;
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
 0x4d2d37 => {
  { let v: u32 = 0x4da058u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2d50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2d50); }
 let mut pc: u32 = 0x4d2d50;
 loop { match pc {
 0x4d2d50 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_004a1580(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2d58(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2d58); }
 let mut pc: u32 = 0x4d2d58;
 loop { match pc {
 0x4d2d58 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x1b0u32); cpu.ecx = v; }
  f_004a4940(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2d66(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2d66); }
 let mut pc: u32 = 0x4d2d66;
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
 0x4d2d66 => {
  { let v: u32 = 0x4da0b0u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2d70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2d70); }
 let mut pc: u32 = 0x4d2d70;
 loop { match pc {
 0x4d2d70 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d2d79); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2d7b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2d7b); }
 let mut pc: u32 = 0x4d2d7b;
 loop { match pc {
 0x4d2d7b => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d2d84); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2d86(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2d86); }
 let mut pc: u32 = 0x4d2d86;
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
 0x4d2d86 => {
  { let v: u32 = 0x4da0e0u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2d90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2d90); }
 let mut pc: u32 = 0x4d2d90;
 loop { match pc {
 0x4d2d90 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049d760(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2d98(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2d98); }
 let mut pc: u32 = 0x4d2d98;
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
 0x4d2d98 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x160u32); cpu.ecx = v; }
  pc = 0x4a10f0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2da6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2da6); }
 let mut pc: u32 = 0x4d2da6;
 loop { match pc {
 0x4d2da6 => {
  { let v = 0x49a0c0u32; cpu.push(v); }
  { let v = 0x12cu32; cpu.push(v); }
  { let v = 0x58u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0x178u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d2dc0); f_004c21c2(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2dc1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2dc1); }
 let mut pc: u32 = 0x4d2dc1;
 loop { match pc {
 0x4d2dc1 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x6898u32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2dcf(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2dcf); }
 let mut pc: u32 = 0x4d2dcf;
 loop { match pc {
 0x4d2dcf => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x68acu32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2ddd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2ddd); }
 let mut pc: u32 = 0x4d2ddd;
 loop { match pc {
 0x4d2ddd => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d2de6); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2de8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2de8); }
 let mut pc: u32 = 0x4d2de8;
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
 0x4d2de8 => {
  { let v: u32 = 0x4da110u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2e00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2e00); }
 let mut pc: u32 = 0x4d2e00;
 loop { match pc {
 0x4d2e00 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049d760(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2e08(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2e08); }
 let mut pc: u32 = 0x4d2e08;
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
 0x4d2e08 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x160u32); cpu.ecx = v; }
  pc = 0x4a10f0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2e16(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2e16); }
 let mut pc: u32 = 0x4d2e16;
 loop { match pc {
 0x4d2e16 => {
  { let v = 0x49a0c0u32; cpu.push(v); }
  { let v = 0x12cu32; cpu.push(v); }
  { let v = 0x58u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0x178u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d2e30); f_004c21c2(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2e31(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2e31); }
 let mut pc: u32 = 0x4d2e31;
 loop { match pc {
 0x4d2e31 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x6898u32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2e3f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2e3f); }
 let mut pc: u32 = 0x4d2e3f;
 loop { match pc {
 0x4d2e3f => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2e47(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2e47); }
 let mut pc: u32 = 0x4d2e47;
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
 0x4d2e47 => {
  { let v: u32 = 0x4da160u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2e60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2e60); }
 let mut pc: u32 = 0x4d2e60;
 loop { match pc {
 0x4d2e60 => {
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2e68(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2e68); }
 let mut pc: u32 = 0x4d2e68;
 loop { match pc {
 0x4d2e68 => {
  { let v: u32 = 0xffffffccu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2e70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2e70); }
 let mut pc: u32 = 0x4d2e70;
 loop { match pc {
 0x4d2e70 => {
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2e78(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2e78); }
 let mut pc: u32 = 0x4d2e78;
 loop { match pc {
 0x4d2e78 => {
  { let v: u32 = 0xffffffd8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2e80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2e80); }
 let mut pc: u32 = 0x4d2e80;
 loop { match pc {
 0x4d2e80 => {
  { let v: u32 = 0xffffffd8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2e88(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2e88); }
 let mut pc: u32 = 0x4d2e88;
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
 0x4d2e88 => {
  { let v: u32 = 0x4da1a8u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2ea0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2ea0); }
 let mut pc: u32 = 0x4d2ea0;
 loop { match pc {
 0x4d2ea0 => {
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2ea8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2ea8); }
 let mut pc: u32 = 0x4d2ea8;
 loop { match pc {
 0x4d2ea8 => {
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2eb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2eb0); }
 let mut pc: u32 = 0x4d2eb0;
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
 0x4d2eb0 => {
  { let v: u32 = 0x4da1f0u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2ec0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2ec0); }
 let mut pc: u32 = 0x4d2ec0;
 loop { match pc {
 0x4d2ec0 => {
  { let v: u32 = 0xffffffc0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2ec8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2ec8); }
 let mut pc: u32 = 0x4d2ec8;
 loop { match pc {
 0x4d2ec8 => {
  { let v: u32 = 0xffffffc4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2ed0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2ed0); }
 let mut pc: u32 = 0x4d2ed0;
 loop { match pc {
 0x4d2ed0 => {
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2ed8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2ed8); }
 let mut pc: u32 = 0x4d2ed8;
 loop { match pc {
 0x4d2ed8 => {
  { let v: u32 = 0xffffffccu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2ee0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2ee0); }
 let mut pc: u32 = 0x4d2ee0;
 loop { match pc {
 0x4d2ee0 => {
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2ee8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2ee8); }
 let mut pc: u32 = 0x4d2ee8;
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
 0x4d2ee8 => {
  { let v: u32 = 0x4da220u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2f00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2f00); }
 let mut pc: u32 = 0x4d2f00;
 loop { match pc {
 0x4d2f00 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2f08(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2f08); }
 let mut pc: u32 = 0x4d2f08;
 loop { match pc {
 0x4d2f08 => {
  { let v: u32 = 0xffffffd4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2f10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2f10); }
 let mut pc: u32 = 0x4d2f10;
 loop { match pc {
 0x4d2f10 => {
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2f18(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2f18); }
 let mut pc: u32 = 0x4d2f18;
 loop { match pc {
 0x4d2f18 => {
  { let v: u32 = 0xffffffd8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2f20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2f20); }
 let mut pc: u32 = 0x4d2f20;
 loop { match pc {
 0x4d2f20 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2f28(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2f28); }
 let mut pc: u32 = 0x4d2f28;
 loop { match pc {
 0x4d2f28 => {
  { let v: u32 = 0xffffffdcu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d2f30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d2f30); }
 let mut pc: u32 = 0x4d2f30;
 loop { match pc {
 0x4d2f30 => {
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
