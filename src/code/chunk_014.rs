#![allow(warnings)]
use recomp_runtime::Cpu;
use super::*;

pub fn f_004cb2c3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cb2c3); }
 let mut pc: u32 = 0x4cb2c3;
 loop { match pc {
 0x4cb2c3 => {
  { cpu.sub32(cpu.r32(0xd3f8d4u32), 0x0u32); }
  if !cpu.zf { pc = 0x4cb2d1; continue; }
  pc = 0x4cb2cc; continue;
 }
 0x4cb2cc => {
  cpu.push(0x4cb2d1); f_004cd00a(cpu);
  pc = 0x4cb2d1; continue;
 }
 0x4cb2d1 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xd3f8ccu32); cpu.esi = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0x22u8); }
  if !cpu.zf { pc = 0x4cb303; continue; }
  pc = 0x4cb2de; continue;
 }
 0x4cb2de => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub8((cpu.eax as u8), 0x22u8); }
  if cpu.zf { pc = 0x4cb2fb; continue; }
  pc = 0x4cb2e6; continue;
 }
 0x4cb2e6 => {
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x4cb2fb; continue; }
  pc = 0x4cb2ea; continue;
 }
 0x4cb2ea => {
  { let v: u32 = (cpu.eax as u8) as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4cb2f3); f_004ce78d(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x4cb2de; continue; }
  pc = 0x4cb2f8; continue;
 }
 0x4cb2f8 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x4cb2de; continue;
 }
 0x4cb2fb => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.esi)), 0x22u8); }
  if !cpu.zf { pc = 0x4cb30d; continue; }
  pc = 0x4cb300; continue;
 }
 0x4cb300 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x4cb30d; continue;
 }
 0x4cb303 => {
  { cpu.sub8((cpu.eax as u8), 0x20u8); }
  if (cpu.cf || cpu.zf) { pc = 0x4cb30d; continue; }
  pc = 0x4cb307; continue;
 }
 0x4cb307 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.esi)), 0x20u8); }
  if (!cpu.cf && !cpu.zf) { pc = 0x4cb307; continue; }
  pc = 0x4cb30d; continue;
 }
 0x4cb30d => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x4cb317; continue; }
  pc = 0x4cb313; continue;
 }
 0x4cb313 => {
  { cpu.sub8((cpu.eax as u8), 0x20u8); }
  if (cpu.cf || cpu.zf) { pc = 0x4cb300; continue; }
  pc = 0x4cb317; continue;
 }
 0x4cb317 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cb31b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cb31b); }
 let mut pc: u32 = 0x4cb31b;
 loop { match pc {
 0x4cb31b => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0xd3f8d4u32), cpu.ebx); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.zf { pc = 0x4cb32d; continue; }
  pc = 0x4cb328; continue;
 }
 0x4cb328 => {
  cpu.push(0x4cb32d); f_004cd00a(cpu);
  pc = 0x4cb32d; continue;
 }
 0x4cb32d => {
  { let v: u32 = cpu.r32(0x9b3bacu32); cpu.esi = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x4cb335; continue;
 }
 0x4cb335 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x4cb34d; continue; }
  pc = 0x4cb33b; continue;
 }
 0x4cb33b => {
  { cpu.sub8((cpu.eax as u8), 0x3du8); }
  if cpu.zf { pc = 0x4cb340; continue; }
  pc = 0x4cb33f; continue;
 }
 0x4cb33f => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x4cb340; continue;
 }
 0x4cb340 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4cb346); f_004c7e00(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.esi = v; }
  pc = 0x4cb335; continue;
 }
 0x4cb34d => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.edi.wrapping_mul(4)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4cb35a); f_004c3a16(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  { let v: u32 = cpu.esi; cpu.w32(0x9b3b88u32, v); }
  if !cpu.zf { pc = 0x4cb36f; continue; }
  pc = 0x4cb367; continue;
 }
 0x4cb367 => {
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x4cb36e); f_004c4d7b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4cb36f; continue;
 }
 0x4cb36f => {
  { let v: u32 = cpu.r32(0x9b3bacu32); cpu.edi = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x4cb3b2; continue; }
  pc = 0x4cb379; continue;
 }
 0x4cb379 => {
  { let v = cpu.ebp; cpu.push(v); }
  pc = 0x4cb37a; continue;
 }
 0x4cb37a => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4cb380); f_004c7e00(cpu);
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), 0x3du8); }
  if cpu.zf { pc = 0x4cb3ab; continue; }
  pc = 0x4cb389; continue;
 }
 0x4cb389 => {
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x4cb38f); f_004c3a16(cpu);
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  if !cpu.zf { pc = 0x4cb39e; continue; }
  pc = 0x4cb396; continue;
 }
 0x4cb396 => {
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x4cb39d); f_004c4d7b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4cb39e; continue;
 }
 0x4cb39e => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x4cb3a6); f_004ca6c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4cb3ab; continue;
 }
 0x4cb3ab => {
  { let v: u32 = cpu.edi.wrapping_add(cpu.ebp); cpu.edi = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x4cb37a; continue; }
  pc = 0x4cb3b1; continue;
 }
 0x4cb3b1 => {
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  pc = 0x4cb3b2; continue;
 }
 0x4cb3b2 => {
  { let v = cpu.r32(0x9b3bacu32); cpu.push(v); }
  cpu.push(0x4cb3bd); f_004c377e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x9b3bacu32, v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = 0x1u32; cpu.w32(0xd3f8d0u32, v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cb3d4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cb3d4); }
 let mut pc: u32 = 0x4cb3d4;
 loop { match pc {
 0x4cb3d4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0xd3f8d4u32), cpu.ebx); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.zf { pc = 0x4cb3eb; continue; }
  pc = 0x4cb3e6; continue;
 }
 0x4cb3e6 => {
  cpu.push(0x4cb3eb); f_004cd00a(cpu);
  pc = 0x4cb3eb; continue;
 }
 0x4cb3eb => {
  { let v: u32 = 0x9b3d58u32; cpu.esi = v; }
  { let v = 0x104u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x4d50d0u32); cpu.push(0x4cb3fd); cpu.call(t);
  { let v: u32 = cpu.r32(0xd3f8ccu32); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x9b3b98u32, v); }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x4cb410; continue; }
  pc = 0x4cb40e; continue;
 }
 0x4cb40e => {
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x4cb410; continue;
 }
 0x4cb410 => {
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4cb420); f_004cb46d(cpu);
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4cb42f); f_004c3a16(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if !cpu.zf { pc = 0x4cb440; continue; }
  pc = 0x4cb438; continue;
 }
 0x4cb438 => {
  { let v = 0x8u32; cpu.push(v); }
  cpu.push(0x4cb43f); f_004c4d7b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4cb440; continue;
 }
 0x4cb440 => {
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4cb456); f_004cb46d(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x9b3b80u32, v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x9b3b7cu32, v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cb46d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cb46d); }
 let mut pc: u32 = 0x4cb46d;
 loop { match pc {
 0x4cb46d => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) & 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x4cb497; continue; }
  pc = 0x4cb48f; continue;
 }
 0x4cb48f => {
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4cb497; continue;
 }
 0x4cb497 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x22u8); }
  if !cpu.zf { pc = 0x4cb4e0; continue; }
  pc = 0x4cb49c; continue;
 }
 0x4cb49c => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8((cpu.edx as u8), 0x22u8); }
  if cpu.zf { pc = 0x4cb4ce; continue; }
  pc = 0x4cb4a5; continue;
 }
 0x4cb4a5 => {
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x4cb4ce; continue; }
  pc = 0x4cb4a9; continue;
 }
 0x4cb4a9 => {
  { let v: u32 = (cpu.edx as u8) as u32; cpu.edx = v; }
  { cpu.and8(cpu.r8(0xd3e661u32.wrapping_add(cpu.edx)), 0x4u8); }
  if cpu.zf { pc = 0x4cb4c1; continue; }
  pc = 0x4cb4b5; continue;
 }
 0x4cb4b5 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x4cb4c1; continue; }
  pc = 0x4cb4bb; continue;
 }
 0x4cb4bb => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x4cb4c1; continue;
 }
 0x4cb4c1 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x4cb49c; continue; }
  pc = 0x4cb4c7; continue;
 }
 0x4cb4c7 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x4cb49c; continue;
 }
 0x4cb4ce => {
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x4cb4d8; continue; }
  pc = 0x4cb4d4; continue;
 }
 0x4cb4d4 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) & 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x4cb4d8; continue;
 }
 0x4cb4d8 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x22u8); }
  if !cpu.zf { pc = 0x4cb523; continue; }
  pc = 0x4cb4dd; continue;
 }
 0x4cb4dd => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x4cb523; continue;
 }
 0x4cb4e0 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x4cb4eb; continue; }
  pc = 0x4cb4e6; continue;
 }
 0x4cb4e6 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x4cb4eb; continue;
 }
 0x4cb4eb => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = (cpu.edx as u8) as u32; cpu.ebx = v; }
  { cpu.and8(cpu.r8(0xd3e661u32.wrapping_add(cpu.ebx)), 0x4u8); }
  if cpu.zf { pc = 0x4cb506; continue; }
  pc = 0x4cb4fa; continue;
 }
 0x4cb4fa => {
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x4cb505; continue; }
  pc = 0x4cb500; continue;
 }
 0x4cb500 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x4cb505; continue;
 }
 0x4cb505 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x4cb506; continue;
 }
 0x4cb506 => {
  { cpu.sub8((cpu.edx as u8), 0x20u8); }
  if cpu.zf { pc = 0x4cb514; continue; }
  pc = 0x4cb50b; continue;
 }
 0x4cb50b => {
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x4cb518; continue; }
  pc = 0x4cb50f; continue;
 }
 0x4cb50f => {
  { cpu.sub8((cpu.edx as u8), 0x9u8); }
  if !cpu.zf { pc = 0x4cb4e0; continue; }
  pc = 0x4cb514; continue;
 }
 0x4cb514 => {
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if !cpu.zf { pc = 0x4cb51b; continue; }
  pc = 0x4cb518; continue;
 }
 0x4cb518 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  pc = 0x4cb523; continue;
 }
 0x4cb51b => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x4cb523; continue; }
  pc = 0x4cb51f; continue;
 }
 0x4cb51f => {
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.esi)) & 0x0u8; cpu.w8(0xffffffffu32.wrapping_add(cpu.esi), v); }
  pc = 0x4cb523; continue;
 }
 0x4cb523 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0x18u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4cb527; continue;
 }
 0x4cb527 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); }
  if cpu.zf { pc = 0x4cb610; continue; }
  pc = 0x4cb530; continue;
 }
 0x4cb530 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), 0x20u8); }
  if cpu.zf { pc = 0x4cb53c; continue; }
  pc = 0x4cb537; continue;
 }
 0x4cb537 => {
  { cpu.sub8((cpu.edx as u8), 0x9u8); }
  if !cpu.zf { pc = 0x4cb53f; continue; }
  pc = 0x4cb53c; continue;
 }
 0x4cb53c => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x4cb530; continue;
 }
 0x4cb53f => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); }
  if cpu.zf { pc = 0x4cb610; continue; }
  pc = 0x4cb548; continue;
 }
 0x4cb548 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x4cb554; continue; }
  pc = 0x4cb54c; continue;
 }
 0x4cb54c => {
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4cb554; continue;
 }
 0x4cb554 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  pc = 0x4cb559; continue;
 }
 0x4cb559 => {
  { let v: u32 = 0x1u32; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x4cb562; continue;
 }
 0x4cb562 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x5cu8); }
  if !cpu.zf { pc = 0x4cb56b; continue; }
  pc = 0x4cb567; continue;
 }
 0x4cb567 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x4cb562; continue;
 }
 0x4cb56b => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x22u8); }
  if !cpu.zf { pc = 0x4cb59c; continue; }
  pc = 0x4cb570; continue;
 }
 0x4cb570 => {
  { cpu.and8((cpu.ebx as u8), 0x1u8); }
  if !cpu.zf { pc = 0x4cb59a; continue; }
  pc = 0x4cb575; continue;
 }
 0x4cb575 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.r32(0x18u32.wrapping_add(cpu.ebp)), cpu.edi); }
  if cpu.zf { pc = 0x4cb589; continue; }
  pc = 0x4cb57c; continue;
 }
 0x4cb57c => {
  { cpu.sub8(cpu.r8(0x1u32.wrapping_add(cpu.eax)), 0x22u8); }
  { let v: u32 = 0x1u32.wrapping_add(cpu.eax); cpu.edx = v; }
  if !cpu.zf { pc = 0x4cb589; continue; }
  pc = 0x4cb585; continue;
 }
 0x4cb585 => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  pc = 0x4cb58c; continue;
 }
 0x4cb589 => {
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4cb58c; continue;
 }
 0x4cb58c => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { cpu.sub32(cpu.r32(0x18u32.wrapping_add(cpu.ebp)), cpu.edx); }
  { let v: u8 = (cpu.zf) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4cb59a; continue;
 }
 0x4cb59a => {
  { let v: u32 = cpu.shr32(cpu.ebx, 1u32); cpu.ebx = v; }
  pc = 0x4cb59c; continue;
 }
 0x4cb59c => {
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x4cb5b1; continue; }
  pc = 0x4cb5a3; continue;
 }
 0x4cb5a3 => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x4cb5a4; continue;
 }
 0x4cb5a4 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x4cb5ac; continue; }
  pc = 0x4cb5a8; continue;
 }
 0x4cb5a8 => {
  { let v: u8 = 0x5cu8; cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x4cb5ac; continue;
 }
 0x4cb5ac => {
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  if !cpu.zf { pc = 0x4cb5a4; continue; }
  pc = 0x4cb5b1; continue;
 }
 0x4cb5b1 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x4cb601; continue; }
  pc = 0x4cb5b7; continue;
 }
 0x4cb5b7 => {
  { cpu.sub32(cpu.r32(0x18u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x4cb5c7; continue; }
  pc = 0x4cb5bd; continue;
 }
 0x4cb5bd => {
  { cpu.sub8((cpu.edx as u8), 0x20u8); }
  if cpu.zf { pc = 0x4cb601; continue; }
  pc = 0x4cb5c2; continue;
 }
 0x4cb5c2 => {
  { cpu.sub8((cpu.edx as u8), 0x9u8); }
  if cpu.zf { pc = 0x4cb601; continue; }
  pc = 0x4cb5c7; continue;
 }
 0x4cb5c7 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x4cb5fb; continue; }
  pc = 0x4cb5cd; continue;
 }
 0x4cb5cd => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x4cb5ea; continue; }
  pc = 0x4cb5d1; continue;
 }
 0x4cb5d1 => {
  { let v: u32 = (cpu.edx as u8) as u32; cpu.ebx = v; }
  { cpu.and8(cpu.r8(0xd3e661u32.wrapping_add(cpu.ebx)), 0x4u8); }
  if cpu.zf { pc = 0x4cb5e3; continue; }
  pc = 0x4cb5dd; continue;
 }
 0x4cb5dd => {
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x4cb5e3; continue;
 }
 0x4cb5e3 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x4cb5f9; continue;
 }
 0x4cb5ea => {
  { let v: u32 = (cpu.edx as u8) as u32; cpu.edx = v; }
  { cpu.and8(cpu.r8(0xd3e661u32.wrapping_add(cpu.edx)), 0x4u8); }
  if cpu.zf { pc = 0x4cb5f9; continue; }
  pc = 0x4cb5f6; continue;
 }
 0x4cb5f6 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x4cb5f9; continue;
 }
 0x4cb5f9 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x4cb5fb; continue;
 }
 0x4cb5fb => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x4cb559; continue;
 }
 0x4cb601 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x4cb609; continue; }
  pc = 0x4cb605; continue;
 }
 0x4cb605 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) & 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x4cb609; continue;
 }
 0x4cb609 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x4cb527; continue;
 }
 0x4cb610 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x4cb617; continue; }
  pc = 0x4cb614; continue;
 }
 0x4cb614 => {
  { let v: u32 = cpu.and32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), 0x0u32); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x4cb617; continue;
 }
 0x4cb617 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.eax))); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cb621(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cb621); }
 let mut pc: u32 = 0x4cb621;
 loop { match pc {
 0x4cb621 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x9b3e5cu32); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4d5068u32); cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if !cpu.zf { pc = 0x4cb66f; continue; }
  pc = 0x4cb63c; continue;
 }
 0x4cb63c => {
  let t = cpu.ebp; cpu.push(0x4cb63e); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x4cb650; continue; }
  pc = 0x4cb644; continue;
 }
 0x4cb644 => {
  { let v: u32 = 0x1u32; cpu.w32(0x9b3e5cu32, v); }
  pc = 0x4cb678; continue;
 }
 0x4cb650 => {
  let t = cpu.r32(0x4d506cu32); cpu.push(0x4cb656); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x4cb74a; continue; }
  pc = 0x4cb660; continue;
 }
 0x4cb660 => {
  { let v: u32 = 0x2u32; cpu.w32(0x9b3e5cu32, v); }
  pc = 0x4cb6fe; continue;
 }
 0x4cb66f => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x4cb6f9; continue; }
  pc = 0x4cb678; continue;
 }
 0x4cb678 => {
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if !cpu.zf { pc = 0x4cb688; continue; }
  pc = 0x4cb67c; continue;
 }
 0x4cb67c => {
  let t = cpu.ebp; cpu.push(0x4cb67e); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x4cb74a; continue; }
  pc = 0x4cb688; continue;
 }
 0x4cb688 => {
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.esi)), (cpu.ebx as u16)); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  if cpu.zf { pc = 0x4cb69d; continue; }
  pc = 0x4cb68f; continue;
 }
 0x4cb68f => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.eax)), (cpu.ebx as u16)); }
  if !cpu.zf { pc = 0x4cb68f; continue; }
  pc = 0x4cb696; continue;
 }
 0x4cb696 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.eax)), (cpu.ebx as u16)); }
  if !cpu.zf { pc = 0x4cb68f; continue; }
  pc = 0x4cb69d; continue;
 }
 0x4cb69d => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4d5128u32); cpu.edi = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 1u32); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  let t = cpu.edi; cpu.push(0x4cb6b6); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { cpu.sub32(cpu.ebp, cpu.ebx); }
  if cpu.zf { pc = 0x4cb6ee; continue; }
  pc = 0x4cb6bc; continue;
 }
 0x4cb6bc => {
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x4cb6c2); f_004c3a16(cpu);
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x4cb6ee; continue; }
  pc = 0x4cb6cb; continue;
 }
 0x4cb6cb => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4cb6d8); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4cb6ea; continue; }
  pc = 0x4cb6dc; continue;
 }
 0x4cb6dc => {
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x4cb6e5); f_004c377e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x4cb6ea; continue;
 }
 0x4cb6ea => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  pc = 0x4cb6ee; continue;
 }
 0x4cb6ee => {
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x4d5070u32); cpu.push(0x4cb6f5); cpu.call(t);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  pc = 0x4cb74c; continue;
 }
 0x4cb6f9 => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x4cb74a; continue; }
  pc = 0x4cb6fe; continue;
 }
 0x4cb6fe => {
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if !cpu.zf { pc = 0x4cb70e; continue; }
  pc = 0x4cb702; continue;
 }
 0x4cb702 => {
  let t = cpu.r32(0x4d506cu32); cpu.push(0x4cb708); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x4cb74a; continue; }
  pc = 0x4cb70e; continue;
 }
 0x4cb70e => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), (cpu.ebx as u8)); }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  if cpu.zf { pc = 0x4cb71e; continue; }
  pc = 0x4cb714; continue;
 }
 0x4cb714 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x4cb714; continue; }
  pc = 0x4cb719; continue;
 }
 0x4cb719 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x4cb714; continue; }
  pc = 0x4cb71e; continue;
 }
 0x4cb71e => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edi); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x4cb729); f_004c3a16(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if !cpu.zf { pc = 0x4cb734; continue; }
  pc = 0x4cb730; continue;
 }
 0x4cb730 => {
  { let v: u32 = cpu.xor32(cpu.esi, cpu.esi); cpu.esi = v; }
  pc = 0x4cb73f; continue;
 }
 0x4cb734 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4cb73c); f_004c9fc0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x4cb73f; continue;
 }
 0x4cb73f => {
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x4d5074u32); cpu.push(0x4cb746); cpu.call(t);
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x4cb74c; continue;
 }
 0x4cb74a => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4cb74c; continue;
 }
 0x4cb74c => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cb753(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cb753); }
 let mut pc: u32 = 0x4cb753;
 loop { match pc {
 0x4cb753 => {
  { let v: u32 = cpu.r32(0x9b3bb4u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.zf { pc = 0x4cb76a; continue; }
  pc = 0x4cb75d; continue;
 }
 0x4cb75d => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4cb78b; continue; }
  pc = 0x4cb761; continue;
 }
 0x4cb761 => {
  { cpu.sub32(cpu.r32(0x4fe914u32), 0x1u32); }
  if !cpu.zf { pc = 0x4cb78b; continue; }
  pc = 0x4cb76a; continue;
 }
 0x4cb76a => {
  { let v = 0xfcu32; cpu.push(v); }
  cpu.push(0x4cb774); f_004cb78c(cpu);
  { let v: u32 = cpu.r32(0x9b3e60u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4cb780; continue; }
  pc = 0x4cb77e; continue;
 }
 0x4cb77e => {
  let t = cpu.eax; cpu.push(0x4cb780); cpu.call(t);
  pc = 0x4cb780; continue;
 }
 0x4cb780 => {
  { let v = 0xffu32; cpu.push(v); }
  cpu.push(0x4cb78a); f_004cb78c(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4cb78b; continue;
 }
 0x4cb78b => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cb78c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cb78c); }
 let mut pc: u32 = 0x4cb78c;
 loop { match pc {
 0x4cb78c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x1a4u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = 0x4ff3b8u32; cpu.eax = v; }
  pc = 0x4cb79f; continue;
 }
 0x4cb79f => {
  { cpu.sub32(cpu.edx, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x4cb7ae; continue; }
  pc = 0x4cb7a3; continue;
 }
 0x4cb7a3 => {
  { let v: u32 = cpu.eax.wrapping_add(0x8u32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, 0x4ff448u32); }
  if (cpu.sf != cpu.of) { pc = 0x4cb79f; continue; }
  pc = 0x4cb7ae; continue;
 }
 0x4cb7ae => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 3u32); cpu.esi = v; }
  { cpu.sub32(cpu.edx, cpu.r32(0x4ff3b8u32.wrapping_add(cpu.esi))); }
  if !cpu.zf { pc = 0x4cb8dc; continue; }
  pc = 0x4cb7c0; continue;
 }
 0x4cb7c0 => {
  { let v: u32 = cpu.r32(0x9b3bb4u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.zf { pc = 0x4cb8b6; continue; }
  pc = 0x4cb7ce; continue;
 }
 0x4cb7ce => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4cb7df; continue; }
  pc = 0x4cb7d2; continue;
 }
 0x4cb7d2 => {
  { cpu.sub32(cpu.r32(0x4fe914u32), 0x1u32); }
  if cpu.zf { pc = 0x4cb8b6; continue; }
  pc = 0x4cb7df; continue;
 }
 0x4cb7df => {
  { cpu.sub32(cpu.edx, 0xfcu32); }
  if cpu.zf { pc = 0x4cb8dc; continue; }
  pc = 0x4cb7eb; continue;
 }
 0x4cb7eb => {
  { let v: u32 = 0xfffffe5cu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  let t = cpu.r32(0x4d50d0u32); cpu.push(0x4cb7ff); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4cb816; continue; }
  pc = 0x4cb803; continue;
 }
 0x4cb803 => {
  { let v: u32 = 0xfffffe5cu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x4d71c8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4cb814); f_004ca6c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4cb816; continue;
 }
 0x4cb816 => {
  { let v: u32 = 0xfffffe5cu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffe5cu32.wrapping_add(cpu.ebp); cpu.edi = v; }
  cpu.push(0x4cb829); f_004c7e00(cpu);
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, 0x3cu32); }
  if (cpu.cf || cpu.zf) { pc = 0x4cb859; continue; }
  pc = 0x4cb830; continue;
 }
 0x4cb830 => {
  { let v: u32 = 0xfffffe5cu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4cb83c); f_004c7e00(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = 0xfffffe5cu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(0x3bu32); cpu.eax = v; }
  { let v = 0x3u32; cpu.push(v); }
  { let v: u32 = cpu.edi.wrapping_add(cpu.eax); cpu.edi = v; }
  { let v = 0x4f106cu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4cb856); f_004c2670(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x4cb859; continue;
 }
 0x4cb859 => {
  { let v: u32 = 0xffffff60u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x4d71acu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4cb86a); f_004ca6c0(cpu);
  { let v: u32 = 0xffffff60u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4cb877); f_004ca6d0(cpu);
  { let v: u32 = 0xffffff60u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x4d71a8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4cb888); f_004ca6d0(cpu);
  { let v = cpu.r32(0x4ff3bcu32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v: u32 = 0xffffff60u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4cb89a); f_004ca6d0(cpu);
  { let v = 0x12010u32; cpu.push(v); }
  { let v: u32 = 0xffffff60u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x4d7180u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4cb8b0); f_004ce7cf(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x4cb8dc; continue;
 }
 0x4cb8b6 => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0x4ff3bcu32.wrapping_add(cpu.esi); cpu.esi = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x4cb8c9); f_004c7e00(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = 0xfffffff4u32; cpu.push(v); }
  let t = cpu.r32(0x4d5118u32); cpu.push(0x4cb8d5); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4d50f8u32); cpu.push(0x4cb8dc); cpu.call(t);
  pc = 0x4cb8dc; continue;
 }
 0x4cb8dc => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cb8e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cb8e0); }
 let mut pc: u32 = 0x4cb8e0;
 loop { match pc {
 0x4cb8e0 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x4cb933; continue; }
  pc = 0x4cb8ec; continue;
 }
 0x4cb8ec => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.esp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { cpu.sub32(cpu.edx, 0x4u32); }
  if cpu.cf { pc = 0x4cb927; continue; }
  pc = 0x4cb8fa; continue;
 }
 0x4cb8fa => {
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x4cb909; continue; }
  pc = 0x4cb901; continue;
 }
 0x4cb901 => {
  { let v: u32 = cpu.edx.wrapping_sub(cpu.ecx); cpu.edx = v; }
  pc = 0x4cb903; continue;
 }
 0x4cb903 => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4cb903; continue; }
  pc = 0x4cb909; continue;
 }
 0x4cb909 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 8u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.edx & 0x3u32; cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x4cb927; continue; }
  pc = 0x4cb921; continue;
 }
 0x4cb921 => {
  { cpu.stos(4, true); }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x4cb92d; continue; }
  pc = 0x4cb927; continue;
 }
 0x4cb927 => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  if !cpu.zf { pc = 0x4cb927; continue; }
  pc = 0x4cb92d; continue;
 }
 0x4cb92d => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4cb933 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cb938(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cb938); }
 let mut pc: u32 = 0x4cb938;
 loop { match pc {
 0x4cb938 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  let t = cpu.r32(0x4d508cu32); cpu.push(0x4cb94a); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4cb950; continue; }
  pc = 0x4cb94e; continue;
 }
 0x4cb94e => {
  { let v: u32 = cpu.xor32(cpu.esi, cpu.esi); cpu.esi = v; }
  pc = 0x4cb950; continue;
 }
 0x4cb950 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cb954(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cb954); }
 let mut pc: u32 = 0x4cb954;
 loop { match pc {
 0x4cb954 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  let t = cpu.r32(0x4d5138u32); cpu.push(0x4cb966); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4cb96c; continue; }
  pc = 0x4cb96a; continue;
 }
 0x4cb96a => {
  { let v: u32 = cpu.xor32(cpu.esi, cpu.esi); cpu.esi = v; }
  pc = 0x4cb96c; continue;
 }
 0x4cb96c => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cb970(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cb970); }
 let mut pc: u32 = 0x4cb970;
 loop { match pc {
 0x4cb970 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.push(v); }
  let t = cpu.r32(0x4d5078u32); cpu.push(0x4cb97e); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4cb984; continue; }
  pc = 0x4cb982; continue;
 }
 0x4cb982 => {
  { let v: u32 = cpu.xor32(cpu.esi, cpu.esi); cpu.esi = v; }
  pc = 0x4cb984; continue;
 }
 0x4cb984 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cb99f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cb99f); }
 let mut pc: u32 = 0x4cb99f;
 loop { match pc {
 0x4cb99f => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x20u32; cpu.push(v); }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v = 0x1fu32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.edx); cpu.ecx = v; }
  { let v: u32 = cpu.edx | 0xffffffffu32; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, (cpu.ecx & 0xff)); cpu.edx = v; }
  { let v: u32 = !cpu.edx; cpu.edx = v; }
  { cpu.and32(cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))), cpu.edx); }
  if !cpu.zf { pc = 0x4cb9e4; continue; }
  pc = 0x4cb9c8; continue;
 }
 0x4cb9c8 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x3u32); }
  if (cpu.sf == cpu.of) { pc = 0x4cb9df; continue; }
  pc = 0x4cb9ce; continue;
 }
 0x4cb9ce => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.eax = v; }
  pc = 0x4cb9d1; continue;
 }
 0x4cb9d1 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x0u32); }
  if !cpu.zf { pc = 0x4cb9e4; continue; }
  pc = 0x4cb9d6; continue;
 }
 0x4cb9d6 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { cpu.sub32(cpu.esi, 0x3u32); }
  if (cpu.sf != cpu.of) { pc = 0x4cb9d1; continue; }
  pc = 0x4cb9df; continue;
 }
 0x4cb9df => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4cb9e4 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cb9e8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cb9e8); }
 let mut pc: u32 = 0x4cb9e8;
 loop { match pc {
 0x4cb9e8 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x20u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x1fu32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.edx); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, (cpu.ecx & 0xff)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.push(v); }
  cpu.push(0x4cba18); f_004ce858(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  if cpu.sf { pc = 0x4cba3a; continue; }
  pc = 0x4cba1e; continue;
 }
 0x4cba1e => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.edi = v; }
  pc = 0x4cba21; continue;
 }
 0x4cba21 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4cba3a; continue; }
  pc = 0x4cba25; continue;
 }
 0x4cba25 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.push(v); }
  cpu.push(0x4cba2f); f_004ce858(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(0x4u32); cpu.edi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.sf == cpu.of) { pc = 0x4cba21; continue; }
  pc = 0x4cba3a; continue;
 }
 0x4cba3a => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cba3e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cba3e); }
 let mut pc: u32 = 0x4cba3e;
 loop { match pc {
 0x4cba3e => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.eax); cpu.edi = v; }
  { let v = 0x20u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x1u32.wrapping_add(cpu.edi); cpu.ebx = v; }
  { let v = 0x20u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v = 0x1fu32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.esi; cpu.idiv32(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.edx); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, (cpu.ecx & 0xff)); cpu.edx = v; }
  { cpu.and32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), cpu.edx); }
  if cpu.zf { pc = 0x4cbaa2; continue; }
  pc = 0x4cba81; continue;
 }
 0x4cba81 => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4cba8b); f_004cb99f(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4cba9f; continue; }
  pc = 0x4cba91; continue;
 }
 0x4cba91 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4cba9a); f_004cb9e8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4cba9f; continue;
 }
 0x4cba9f => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x4cbaa2; continue;
 }
 0x4cbaa2 => {
  { let v: u32 = cpu.edx | 0xffffffffu32; cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, (cpu.ecx & 0xff)); cpu.edx = v; }
  { let v = 0x3u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) & cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (cpu.sf == cpu.of) { pc = 0x4cbac2; continue; }
  pc = 0x4cbab6; continue;
 }
 0x4cbab6 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.eax); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { cpu.stos(4, true); }
  pc = 0x4cbac2; continue;
 }
 0x4cbac2 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cbaca(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cbaca); }
 let mut pc: u32 = 0x4cbaca;
 loop { match pc {
 0x4cbaca => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x3u32; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  pc = 0x4cbad8; continue;
 }
 0x4cbad8 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.add32(cpu.eax, 0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  if !cpu.zf { pc = 0x4cbad8; continue; }
  pc = 0x4cbae3; continue;
 }
 0x4cbae3 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cbae5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cbae5); }
 let mut pc: u32 = 0x4cbae5;
 loop { match pc {
 0x4cbae5 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { cpu.stos(4, false); }
  { cpu.stos(4, false); }
  { cpu.stos(4, false); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cbaf1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cbaf1); }
 let mut pc: u32 = 0x4cbaf1;
 loop { match pc {
 0x4cbaf1 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x4cbaf7; continue;
 }
 0x4cbaf7 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x0u32); }
  if !cpu.zf { pc = 0x4cbb09; continue; }
  pc = 0x4cbafc; continue;
 }
 0x4cbafc => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, 0x3u32); }
  if (cpu.sf != cpu.of) { pc = 0x4cbaf7; continue; }
  pc = 0x4cbb05; continue;
 }
 0x4cbb05 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4cbb09 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cbb0c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cbb0c); }
 let mut pc: u32 = 0x4cbb0c;
 loop { match pc {
 0x4cbb0c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x20u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.esi | 0xffffffffu32; cpu.esi = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = 0x3u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.esi, (cpu.ecx & 0xff)); cpu.esi = v; }
  { let v: u32 = cpu.ebx.wrapping_sub(cpu.edx); cpu.ebx = v; }
  { let v: u32 = !cpu.esi; cpu.esi = v; }
  pc = 0x4cbb42; continue;
 }
 0x4cbb42 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.eax, (cpu.ecx & 0xff)); cpu.eax = v; }
  { let v: u32 = cpu.eax | cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.shl32(cpu.eax, (cpu.ecx & 0xff)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x4cbb42; continue; }
  pc = 0x4cbb66; continue;
 }
 0x4cbb66 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v = 0x8u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 2u32); cpu.esi = v; }
  pc = 0x4cbb74; continue;
 }
 0x4cbb74 => {
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if (cpu.sf != cpu.of) { pc = 0x4cbb87; continue; }
  pc = 0x4cbb78; continue;
 }
 0x4cbb78 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(1))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
  pc = 0x4cbb8e; continue;
 }
 0x4cbb87 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1))) & 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  pc = 0x4cbb8e; continue;
 }
 0x4cbb8e => {
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.sub32(cpu.ecx, 0x4u32); cpu.ecx = v; }
  if !cpu.sf { pc = 0x4cbb74; continue; }
  pc = 0x4cbb94; continue;
 }
 0x4cbb94 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cbb99(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cbb99); }
 let mut pc: u32 = 0x4cbb99;
 loop { match pc {
 0x4cbb99 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r16(0xau32.wrapping_add(cpu.eax)) as u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.ecx & 0x8000u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x6u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x2u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r16(0x0u32.wrapping_add(cpu.eax)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.ebx & 0x7fffu32; cpu.ebx = v; }
  { let v: u32 = cpu.ebx.wrapping_sub(0x3fffu32); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, 0xffffc001u32); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x4cbc06; continue; }
  pc = 0x4cbbe0; continue;
 }
 0x4cbbe0 => {
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4cbbeb); f_004cbaf1(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4cbcc5; continue; }
  pc = 0x4cbbf4; continue;
 }
 0x4cbbf4 => {
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4cbbfd); f_004cbae5(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4cbbfe; continue;
 }
 0x4cbbfe => {
  { let v = 0x2u32; cpu.push(v); }
  pc = 0x4cbc00; continue;
 }
 0x4cbc00 => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x4cbcc7; continue;
 }
 0x4cbc06 => {
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4cbc13); f_004cbaca(cpu);
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.push(v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4cbc1f); f_004cba3e(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4cbc27; continue; }
  pc = 0x4cbc26; continue;
 }
 0x4cbc26 => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x4cbc27; continue;
 }
 0x4cbc27 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.r32(0x8u32.wrapping_add(cpu.edi))); cpu.ecx = v; }
  { cpu.sub32(cpu.ebx, cpu.ecx); }
  if (cpu.sf == cpu.of) { pc = 0x4cbc3f; continue; }
  pc = 0x4cbc33; continue;
 }
 0x4cbc33 => {
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4cbc3c); f_004cbae5(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4cbc7b; continue;
 }
 0x4cbc3f => {
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4cbc82; continue; }
  pc = 0x4cbc43; continue;
 }
 0x4cbc43 => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4cbc54); f_004cbaca(cpu);
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4cbc5e); f_004cbb0c(cpu);
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.push(v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4cbc6a); f_004cba3e(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4cbc78); f_004cbb0c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x20u32); cpu.esp = v; }
  pc = 0x4cbc7b; continue;
 }
 0x4cbc7b => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x4cbbfe; continue;
 }
 0x4cbc82 => {
  { cpu.sub32(cpu.ebx, cpu.r32(0x0u32.wrapping_add(cpu.edi))); }
  if (cpu.sf != cpu.of) { pc = 0x4cbcae; continue; }
  pc = 0x4cbc86; continue;
 }
 0x4cbc86 => {
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4cbc8f); f_004cbae5(cpu);
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.push(v); }
  { let v: u8 = cpu.r8(0xfffffff7u32.wrapping_add(cpu.ebp)) | 0x80u8; cpu.w8(0xfffffff7u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4cbc9f); f_004cbb0c(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.edi))); cpu.esi = v; }
  { let v = 0x1u32; cpu.push(v); }
  pc = 0x4cbc00; continue;
 }
 0x4cbcae => {
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u8 = cpu.r8(0xfffffff7u32.wrapping_add(cpu.ebp)) & 0x7fu8; cpu.w8(0xfffffff7u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi.wrapping_add(cpu.ebx); cpu.esi = v; }
  cpu.push(0x4cbcc3); f_004cbb0c(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4cbcc5; continue;
 }
 0x4cbcc5 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x4cbcc7; continue;
 }
 0x4cbcc7 => {
  { let v = 0x1fu32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.r32(0xcu32.wrapping_add(cpu.edi))); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.edi)); cpu.edi = v; }
  { let v: u32 = cpu.shl32(cpu.esi, (cpu.ecx & 0xff)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.sbb32(cpu.ecx, cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x80000000u32; cpu.ecx = v; }
  { let v: u32 = cpu.esi | cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.esi | cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { cpu.sub32(cpu.edi, 0x40u32); }
  if !cpu.zf { pc = 0x4cbcf6; continue; }
  pc = 0x4cbce9; continue;
 }
 0x4cbce9 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x4cbd00; continue;
 }
 0x4cbcf6 => {
  { cpu.sub32(cpu.edi, 0x20u32); }
  if !cpu.zf { pc = 0x4cbd00; continue; }
  pc = 0x4cbcfb; continue;
 }
 0x4cbcfb => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x4cbd00; continue;
 }
 0x4cbd00 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cbd05(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cbd05); }
 let mut pc: u32 = 0x4cbd05;
 loop { match pc {
 0x4cbd05 => {
  { let v = 0x4ff450u32; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x4cbd17); f_004cbb99(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cbd1b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cbd1b); }
 let mut pc: u32 = 0x4cbd1b;
 loop { match pc {
 0x4cbd1b => {
  { let v = 0x4ff468u32; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x4cbd2d); f_004cbb99(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cbd31(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cbd31); }
 let mut pc: u32 = 0x4cbd31;
 loop { match pc {
 0x4cbd31 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4cbd4d); f_004cc436(cpu);
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4cbd59); f_004cbd05(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x24u32); cpu.esp = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cbd5e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cbd5e); }
 let mut pc: u32 = 0x4cbd5e;
 loop { match pc {
 0x4cbd5e => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4cbd7a); f_004cc436(cpu);
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4cbd86); f_004cbd1b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x24u32); cpu.esp = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cbd8b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cbd8b); }
 let mut pc: u32 = 0x4cbd8b;
 loop { match pc {
 0x4cbd8b => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x1u32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v: u8 = 0x30u8; cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4cbdc8; continue; }
  pc = 0x4cbda9; continue;
 }
 0x4cbda9 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x4cbdae; continue;
 }
 0x4cbdae => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x4cbdba; continue; }
  pc = 0x4cbdb4; continue;
 }
 0x4cbdb4 => {
  { let v: u32 = (cpu.edx as u8) as i8 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  pc = 0x4cbdbd; continue;
 }
 0x4cbdba => {
  { let v = 0x30u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  pc = 0x4cbdbd; continue;
 }
 0x4cbdbd => {
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0x8u32.wrapping_add(cpu.ebp))); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x4cbdae; continue; }
  pc = 0x4cbdc5; continue;
 }
 0x4cbdc5 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  pc = 0x4cbdc8; continue;
 }
 0x4cbdc8 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) & 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if (cpu.sf != cpu.of) { pc = 0x4cbde1; continue; }
  pc = 0x4cbdcf; continue;
 }
 0x4cbdcf => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), 0x35u8); }
  if (cpu.sf != cpu.of) { pc = 0x4cbde1; continue; }
  pc = 0x4cbdd4; continue;
 }
 0x4cbdd4 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x39u8); }
  if !cpu.zf { pc = 0x4cbddf; continue; }
  pc = 0x4cbdda; continue;
 }
 0x4cbdda => {
  { let v: u8 = 0x30u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4cbdd4; continue;
 }
 0x4cbddf => {
  { let v: u8 = cpu.inc8(cpu.r8(0x0u32.wrapping_add(cpu.eax))); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4cbde1; continue;
 }
 0x4cbde1 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.esi)), 0x31u8); }
  if !cpu.zf { pc = 0x4cbdeb; continue; }
  pc = 0x4cbde6; continue;
 }
 0x4cbde6 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x4u32.wrapping_add(cpu.edx))); cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  pc = 0x4cbdfd; continue;
 }
 0x4cbdeb => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4cbdf1); f_004c7e00(cpu);
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4cbdfa); f_004c2c00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  pc = 0x4cbdfd; continue;
 }
 0x4cbdfd => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cbe02(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cbe02); }
 let mut pc: u32 = 0x4cbe02;
 loop { match pc {
 0x4cbe02 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x28u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4cbe17); f_004cbe5e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = 0xffffffd8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.esi = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x11u32; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.edi = v; }
  { cpu.movs(4, false); }
  { cpu.movs(4, false); }
  { cpu.movs(2, false); }
  cpu.push(0x4cbe32); f_004ce9f9(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r8(0xffffffdau32.wrapping_add(cpu.ebp)) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r16(0xffffffd8u32.wrapping_add(cpu.ebp)) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0xffffffdcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4cbe52); f_004ca6c0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cbe5e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cbe5e); }
 let mut pc: u32 = 0x4cbe5e;
 loop { match pc {
 0x4cbe5e => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u16 = cpu.r16(0x6u32.wrapping_add(cpu.edx)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u32 = 0x7ffu32; cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x8000u32; cpu.eax = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 4u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = (cpu.ecx as u16) as u32; cpu.ebx = v; }
  { let v: u32 = 0x80000000u32; cpu.esi = v; }
  { let v: u32 = cpu.eax & 0xfffffu32; cpu.eax = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x4cbeac; continue; }
  pc = 0x4cbe99; continue;
 }
 0x4cbe99 => {
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if cpu.zf { pc = 0x4cbea5; continue; }
  pc = 0x4cbe9d; continue;
 }
 0x4cbe9d => {
  { let v: u32 = 0x3c00u32.wrapping_add(cpu.ecx); cpu.edi = v; }
  pc = 0x4cbecd; continue;
 }
 0x4cbea5 => {
  { let v: u32 = 0x7fffu32; cpu.edi = v; }
  pc = 0x4cbecd; continue;
 }
 0x4cbeac => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if !cpu.zf { pc = 0x4cbec4; continue; }
  pc = 0x4cbeb2; continue;
 }
 0x4cbeb2 => {
  { cpu.sub32(cpu.edx, cpu.ebx); }
  if !cpu.zf { pc = 0x4cbec4; continue; }
  pc = 0x4cbeb6; continue;
 }
 0x4cbeb6 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x8u32.wrapping_add(cpu.eax), v); }
  pc = 0x4cbf0f; continue;
 }
 0x4cbec4 => {
  { let v: u32 = 0x3c01u32.wrapping_add(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4cbecd; continue;
 }
 0x4cbecd => {
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 21u32); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 11u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx | cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx | cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 11u32); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4cbee5; continue;
 }
 0x4cbee5 => {
  { cpu.and32(cpu.esi, cpu.ecx); }
  if !cpu.zf { pc = 0x4cbf06; continue; }
  pc = 0x4cbee9; continue;
 }
 0x4cbee9 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.ebx, 31u32); cpu.ebx = v; }
  { let v: u32 = cpu.ebx | cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.edx.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edi.wrapping_add(0xffffu32); cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  pc = 0x4cbee5; continue;
 }
 0x4cbf06 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.or32(cpu.ecx, cpu.edi); cpu.ecx = v; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0x8u32.wrapping_add(cpu.eax), v); }
  pc = 0x4cbf0f; continue;
 }
 0x4cbf0f => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cbf14(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cbf14); }
 let mut pc: u32 = 0x4cbf14;
 loop { match pc {
 0x4cbf14 => {
  { let v = 0x2u32; cpu.push(v); }
  cpu.push(0x4cbf1b); f_004c4d7b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cbf1d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cbf1d); }
 let mut pc: u32 = 0x4cbf1d;
 loop { match pc {
 0x4cbf1d => {
  { let v: u32 = cpu.inc32(cpu.r32(0x9b3c4cu32)); cpu.w32(0x9b3c4cu32, v); }
  { let v = 0x1000u32; cpu.push(v); }
  cpu.push(0x4cbf2d); f_004c3a16(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  if cpu.zf { pc = 0x4cbf46; continue; }
  pc = 0x4cbf39; continue;
 }
 0x4cbf39 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)) | 0x8u32; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x1000u32; cpu.w32(0x18u32.wrapping_add(cpu.ecx), v); }
  pc = 0x4cbf57; continue;
 }
 0x4cbf46 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)) | 0x4u32; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x2u32; cpu.w32(0x18u32.wrapping_add(cpu.ecx), v); }
  pc = 0x4cbf57; continue;
 }
 0x4cbf57 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.r32(0x4u32.wrapping_add(cpu.ecx)), 0x0u32); cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cbf61(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cbf61); }
 let mut pc: u32 = 0x4cbf61;
 loop { match pc {
 0x4cbf61 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0xd3e8a0u32)); }
  if cpu.cf { pc = 0x4cbf70; continue; }
  pc = 0x4cbf6d; continue;
 }
 0x4cbf6d => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4cbf70 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xd3e7a0u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.and32(cpu.eax, 0x40u32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cbf8a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cbf8a); }
 let mut pc: u32 = 0x4cbf8a;
 loop { match pc {
 0x4cbf8a => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0xd3f8c8u32; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x4d51d0u32); cpu.push(0x4cbf9c); cpu.call(t);
  { let v: u32 = cpu.r32(0x4d51ccu32); cpu.edi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0xd3f8c4u32), cpu.ebx); }
  if cpu.zf { pc = 0x4cbfba; continue; }
  pc = 0x4cbfac; continue;
 }
 0x4cbfac => {
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4cbfaf); cpu.call(t);
  { let v = 0x13u32; cpu.push(v); }
  cpu.push(0x4cbfb6); f_004c5a9a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x4cbfba; continue;
 }
 0x4cbfba => {
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4cbfc5); f_004cbfe3(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x4cbfd8; continue; }
  pc = 0x4cbfce; continue;
 }
 0x4cbfce => {
  { let v = 0x13u32; cpu.push(v); }
  cpu.push(0x4cbfd5); f_004c5afb(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4cbfdb; continue;
 }
 0x4cbfd8 => {
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4cbfdb); cpu.call(t);
  pc = 0x4cbfdb; continue;
 }
 0x4cbfdb => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cbfe3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cbfe3); }
 let mut pc: u32 = 0x4cbfe3;
 loop { match pc {
 0x4cbfe3 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4cbfef; continue; }
  pc = 0x4cbfed; continue;
 }
 0x4cbfed => {
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4cbfef => {
  { cpu.sub32(cpu.r32(0x9b3c30u32), 0x0u32); }
  if !cpu.zf { pc = 0x4cc00a; continue; }
  pc = 0x4cbff8; continue;
 }
 0x4cbff8 => {
  { let v: u16 = cpu.r16(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), 0xffu16); }
  if (!cpu.cf && !cpu.zf) { pc = 0x4cc03c; continue; }
  pc = 0x4cc003; continue;
 }
 0x4cc003 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4cc00a => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x4fed4cu32); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x220u32; cpu.push(v); }
  { let v = cpu.r32(0x9b3c40u32); cpu.push(v); }
  let t = cpu.r32(0x4d5128u32); cpu.push(0x4cc032); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4cc03c; continue; }
  pc = 0x4cc036; continue;
 }
 0x4cc036 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x4cc04a; continue; }
  pc = 0x4cc03c; continue;
 }
 0x4cc03c => {
  cpu.push(0x4cc041); f_004c3da3(cpu);
  { let v: u32 = 0x2au32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x4cc04a; continue;
 }
 0x4cc04a => {
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cc050(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cc050); }
 let mut pc: u32 = 0x4cc050;
 loop { match pc {
 0x4cc050 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x4cc072; continue; }
  pc = 0x4cc05a; continue;
 }
 0x4cc05a => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v = cpu.ecx; cpu.div32(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.div32(v); }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  pc = 0x4cc0b3; continue;
 }
 0x4cc072 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  pc = 0x4cc080; continue;
 }
 0x4cc080 => {
  { let v: u32 = cpu.shr32(cpu.ecx, 1u32); cpu.ecx = v; }
  { let v: u32 = cpu.rcr32(cpu.ebx, 1u32); cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.edx, 1u32); cpu.edx = v; }
  { let v: u32 = cpu.rcr32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.ecx, cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4cc080; continue; }
  pc = 0x4cc08c; continue;
 }
 0x4cc08c => {
  { let v = cpu.ebx; cpu.div32(v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.mul32(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.mul32(v); }
  { let v: u32 = cpu.add32(cpu.edx, cpu.ecx); cpu.edx = v; }
  if cpu.cf { pc = 0x4cc0ae; continue; }
  pc = 0x4cc0a0; continue;
 }
 0x4cc0a0 => {
  { cpu.sub32(cpu.edx, cpu.r32(0x10u32.wrapping_add(cpu.esp))); }
  if (!cpu.cf && !cpu.zf) { pc = 0x4cc0ae; continue; }
  pc = 0x4cc0a6; continue;
 }
 0x4cc0a6 => {
  if cpu.cf { pc = 0x4cc0af; continue; }
  pc = 0x4cc0a8; continue;
 }
 0x4cc0a8 => {
  { cpu.sub32(cpu.eax, cpu.r32(0xcu32.wrapping_add(cpu.esp))); }
  if (cpu.cf || cpu.zf) { pc = 0x4cc0af; continue; }
  pc = 0x4cc0ae; continue;
 }
 0x4cc0ae => {
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  pc = 0x4cc0af; continue;
 }
 0x4cc0af => {
  { let v: u32 = cpu.xor32(cpu.edx, cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x4cc0b3; continue;
 }
 0x4cc0b3 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cc0c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cc0c0); }
 let mut pc: u32 = 0x4cc0c0;
 loop { match pc {
 0x4cc0c0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x4cc0e1; continue; }
  pc = 0x4cc0c9; continue;
 }
 0x4cc0c9 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v = cpu.ecx; cpu.div32(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.div32(v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.xor32(cpu.edx, cpu.edx); cpu.edx = v; }
  pc = 0x4cc131; continue;
 }
 0x4cc0e1 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  pc = 0x4cc0ef; continue;
 }
 0x4cc0ef => {
  { let v: u32 = cpu.shr32(cpu.ecx, 1u32); cpu.ecx = v; }
  { let v: u32 = cpu.rcr32(cpu.ebx, 1u32); cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.edx, 1u32); cpu.edx = v; }
  { let v: u32 = cpu.rcr32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.ecx, cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4cc0ef; continue; }
  pc = 0x4cc0fb; continue;
 }
 0x4cc0fb => {
  { let v = cpu.ebx; cpu.div32(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.mul32(v); }
  { let a = cpu.ecx; let b = cpu.eax; { let v: u32 = b; cpu.ecx = v; } { let v: u32 = a; cpu.eax = v; } }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.mul32(v); }
  { let v: u32 = cpu.add32(cpu.edx, cpu.ecx); cpu.edx = v; }
  if cpu.cf { pc = 0x4cc11a; continue; }
  pc = 0x4cc10c; continue;
 }
 0x4cc10c => {
  { cpu.sub32(cpu.edx, cpu.r32(0xcu32.wrapping_add(cpu.esp))); }
  if (!cpu.cf && !cpu.zf) { pc = 0x4cc11a; continue; }
  pc = 0x4cc112; continue;
 }
 0x4cc112 => {
  if cpu.cf { pc = 0x4cc122; continue; }
  pc = 0x4cc114; continue;
 }
 0x4cc114 => {
  { cpu.sub32(cpu.eax, cpu.r32(0x8u32.wrapping_add(cpu.esp))); }
  if (cpu.cf || cpu.zf) { pc = 0x4cc122; continue; }
  pc = 0x4cc11a; continue;
 }
 0x4cc11a => {
  { let v: u32 = cpu.sub32(cpu.eax, cpu.r32(0x10u32.wrapping_add(cpu.esp))); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.edx, cpu.r32(0x14u32.wrapping_add(cpu.esp))); cpu.edx = v; }
  pc = 0x4cc122; continue;
 }
 0x4cc122 => {
  { let v: u32 = cpu.sub32(cpu.eax, cpu.r32(0x8u32.wrapping_add(cpu.esp))); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.edx, cpu.r32(0xcu32.wrapping_add(cpu.esp))); cpu.edx = v; }
  { let v: u32 = cpu.neg32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.edx, 0x0u32); cpu.edx = v; }
  pc = 0x4cc131; continue;
 }
 0x4cc131 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cc135(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cc135); }
 let mut pc: u32 = 0x4cc135;
 loop { match pc {
 0x4cc135 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cc138(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cc138); }
 let mut pc: u32 = 0x4cc138;
 loop { match pc {
 0x4cc138 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0xd3f8c8u32; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x4d51d0u32); cpu.push(0x4cc14a); cpu.call(t);
  { let v: u32 = cpu.r32(0x4d51ccu32); cpu.edi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0xd3f8c4u32), cpu.ebx); }
  if cpu.zf { pc = 0x4cc168; continue; }
  pc = 0x4cc15a; continue;
 }
 0x4cc15a => {
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4cc15d); cpu.call(t);
  { let v = 0x13u32; cpu.push(v); }
  cpu.push(0x4cc164); f_004c5a9a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x4cc168; continue;
 }
 0x4cc168 => {
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4cc176); f_004cc195(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x4cc18a; continue; }
  pc = 0x4cc180; continue;
 }
 0x4cc180 => {
  { let v = 0x13u32; cpu.push(v); }
  cpu.push(0x4cc187); f_004c5afb(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4cc18d; continue;
 }
 0x4cc18a => {
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4cc18d); cpu.call(t);
  pc = 0x4cc18d; continue;
 }
 0x4cc18d => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cc195(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cc195); }
 let mut pc: u32 = 0x4cc195;
 loop { match pc {
 0x4cc195 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x4cc1b8; continue; }
  pc = 0x4cc1a3; continue;
 }
 0x4cc1a3 => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if cpu.zf { pc = 0x4cc1b8; continue; }
  pc = 0x4cc1a8; continue;
 }
 0x4cc1a8 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x4cc1be; continue; }
  pc = 0x4cc1ae; continue;
 }
 0x4cc1ae => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x4cc1b8; continue; }
  pc = 0x4cc1b5; continue;
 }
 0x4cc1b5 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4cc1b8; continue;
 }
 0x4cc1b8 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4cc1ba; continue;
 }
 0x4cc1ba => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4cc1be => {
  { cpu.sub32(cpu.r32(0x9b3c30u32), cpu.ebx); }
  if !cpu.zf { pc = 0x4cc1d9; continue; }
  pc = 0x4cc1c6; continue;
 }
 0x4cc1c6 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x4cc1d4; continue; }
  pc = 0x4cc1cd; continue;
 }
 0x4cc1cd => {
  { let v: u16 = (cpu.eax as u8) as u16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x4cc1d4; continue;
 }
 0x4cc1d4 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x4cc1ba; continue;
 }
 0x4cc1d9 => {
  { let v: u32 = cpu.r32(0x4feb40u32); cpu.ecx = v; }
  { let v: u32 = (cpu.eax as u8) as u32; cpu.eax = v; }
  { cpu.and8(cpu.r8(0x1u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))), 0x80u8); }
  if cpu.zf { pc = 0x4cc237; continue; }
  pc = 0x4cc1e9; continue;
 }
 0x4cc1e9 => {
  { let v: u32 = cpu.r32(0x4fed4cu32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4cc21d; continue; }
  pc = 0x4cc1f3; continue;
 }
 0x4cc1f3 => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x4cc227; continue; }
  pc = 0x4cc1f8; continue;
 }
 0x4cc1f8 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), cpu.ebx); }
  { let v: u8 = (!cpu.zf) as u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x9u32; cpu.push(v); }
  { let v = cpu.r32(0x9b3c40u32); cpu.push(v); }
  let t = cpu.r32(0x4d5130u32); cpu.push(0x4cc214); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.r32(0x4fed4cu32); cpu.eax = v; }
  if !cpu.zf { pc = 0x4cc1ba; continue; }
  pc = 0x4cc21d; continue;
 }
 0x4cc21d => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), cpu.eax); }
  if cpu.cf { pc = 0x4cc227; continue; }
  pc = 0x4cc222; continue;
 }
 0x4cc222 => {
  { cpu.sub8(cpu.r8(0x1u32.wrapping_add(cpu.esi)), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x4cc1ba; continue; }
  pc = 0x4cc227; continue;
 }
 0x4cc227 => {
  cpu.push(0x4cc22c); f_004c3da3(cpu);
  { let v: u32 = 0x2au32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x4cc1ba; continue;
 }
 0x4cc237 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), cpu.ebx); }
  { let v: u8 = (!cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x9u32; cpu.push(v); }
  { let v = cpu.r32(0x9b3c40u32); cpu.push(v); }
  let t = cpu.r32(0x4d5130u32); cpu.push(0x4cc254); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4cc1d4; continue; }
  pc = 0x4cc25c; continue;
 }
 0x4cc25c => {
  pc = 0x4cc227; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cc260(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cc260); }
 let mut pc: u32 = 0x4cc260;
 loop { match pc {
 0x4cc260 => {
  { cpu.sub8((cpu.ecx as u8), 0x40u8); }
  if !cpu.cf { pc = 0x4cc27a; continue; }
  pc = 0x4cc265; continue;
 }
 0x4cc265 => {
  { cpu.sub8((cpu.ecx as u8), 0x20u8); }
  if !cpu.cf { pc = 0x4cc270; continue; }
  pc = 0x4cc26a; continue;
 }
 0x4cc26a => {
  { let v: u32 = cpu.shld32(cpu.edx, cpu.eax, (cpu.ecx & 0xff)); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, (cpu.ecx & 0xff)); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4cc270 => {
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8) & 0x1fu8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.shl32(cpu.edx, (cpu.ecx & 0xff)); cpu.edx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4cc27a => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.xor32(cpu.edx, cpu.edx); cpu.edx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cc27f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cc27f); }
 let mut pc: u32 = 0x4cc27f;
 loop { match pc {
 0x4cc27f => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0xffffffffu32); }
  { let v = cpu.esi; cpu.push(v); }
  if cpu.zf { pc = 0x4cc2cb; continue; }
  pc = 0x4cc28a; continue;
 }
 0x4cc28a => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and8((cpu.eax as u8), 0x1u8); }
  if !cpu.zf { pc = 0x4cc29d; continue; }
  pc = 0x4cc295; continue;
 }
 0x4cc295 => {
  { cpu.and8((cpu.eax as u8), 0x80u8); }
  if cpu.zf { pc = 0x4cc2cb; continue; }
  pc = 0x4cc299; continue;
 }
 0x4cc299 => {
  { cpu.and8((cpu.eax as u8), 0x2u8); }
  if !cpu.zf { pc = 0x4cc2cb; continue; }
  pc = 0x4cc29d; continue;
 }
 0x4cc29d => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esi)), 0x0u32); }
  if !cpu.zf { pc = 0x4cc2aa; continue; }
  pc = 0x4cc2a3; continue;
 }
 0x4cc2a3 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4cc2a9); f_004cbf1d(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4cc2aa; continue;
 }
 0x4cc2aa => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x8u32.wrapping_add(cpu.esi))); }
  if !cpu.zf { pc = 0x4cc2ba; continue; }
  pc = 0x4cc2b1; continue;
 }
 0x4cc2b1 => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.esi)), 0x0u32); }
  if !cpu.zf { pc = 0x4cc2cb; continue; }
  pc = 0x4cc2b7; continue;
 }
 0x4cc2b7 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x4cc2ba; continue;
 }
 0x4cc2ba => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.esi)), 0x40u8); }
  if cpu.zf { pc = 0x4cc2d1; continue; }
  pc = 0x4cc2c0; continue;
 }
 0x4cc2c0 => {
  { let v: u32 = cpu.dec32(cpu.r32(0x0u32.wrapping_add(cpu.esi))); cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x4cc2d7; continue; }
  pc = 0x4cc2c8; continue;
 }
 0x4cc2c8 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x4cc2cb; continue;
 }
 0x4cc2cb => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x4cc2ce; continue;
 }
 0x4cc2ce => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4cc2d1 => {
  { let v: u32 = cpu.dec32(cpu.r32(0x0u32.wrapping_add(cpu.esi))); cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4cc2d7; continue;
 }
 0x4cc2d7 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x4u32.wrapping_add(cpu.esi))); cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.eax as u8) & 0xefu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8) | 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0xffu32); cpu.eax = v; }
  pc = 0x4cc2ce; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cc2ed(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cc2ed); }
 let mut pc: u32 = 0x4cc2ed;
 loop { match pc {
 0x4cc2ed => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d71e0u32; cpu.push(v); }
  { let v = 0x4c69c4u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x9b3e64u32); cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if !cpu.zf { pc = 0x4cc35c; continue; }
  pc = 0x4cc31e; continue;
 }
 0x4cc31e => {
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x4d6b00u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x4d5064u32); cpu.push(0x4cc332); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4cc33a; continue; }
  pc = 0x4cc336; continue;
 }
 0x4cc336 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x4cc357; continue;
 }
 0x4cc33a => {
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x4d6afcu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x4d5060u32); cpu.push(0x4cc34c); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4cc422; continue; }
  pc = 0x4cc354; continue;
 }
 0x4cc354 => {
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x4cc357; continue;
 }
 0x4cc357 => {
  { let v: u32 = cpu.eax; cpu.w32(0x9b3e64u32, v); }
  pc = 0x4cc35c; continue;
 }
 0x4cc35c => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x4cc385; continue; }
  pc = 0x4cc361; continue;
 }
 0x4cc361 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if !cpu.zf { pc = 0x4cc36d; continue; }
  pc = 0x4cc368; continue;
 }
 0x4cc368 => {
  { let v: u32 = cpu.r32(0x9b3c30u32); cpu.eax = v; }
  pc = 0x4cc36d; continue;
 }
 0x4cc36d => {
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4d5060u32); cpu.push(0x4cc380); cpu.call(t);
  pc = 0x4cc424; continue;
 }
 0x4cc385 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x4cc422; continue; }
  pc = 0x4cc38e; continue;
 }
 0x4cc38e => {
  { cpu.sub32(cpu.r32(0x18u32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if !cpu.zf { pc = 0x4cc39b; continue; }
  pc = 0x4cc393; continue;
 }
 0x4cc393 => {
  { let v: u32 = cpu.r32(0x9b3c40u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4cc39b; continue;
 }
 0x4cc39b => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x8u32; cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4d5130u32); cpu.push(0x4cc3b8); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x4cc422; continue; }
  pc = 0x4cc3bf; continue;
 }
 0x4cc3bf => {
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x3u32); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) & 0xfcu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.push(0x4cc3d1); f_004c2920(cpu);
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4cc3e1); f_004cb8e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x4cc3f1; continue;
 }
 0x4cc3f1 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x4cc422; continue; }
  pc = 0x4cc3f9; continue;
 }
 0x4cc3f9 => {
  { let v = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4d5130u32); cpu.push(0x4cc40e); cpu.call(t);
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x4cc422; continue; }
  pc = 0x4cc412; continue;
 }
 0x4cc412 => {
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4d5064u32); cpu.push(0x4cc420); cpu.call(t);
  pc = 0x4cc424; continue;
 }
 0x4cc422 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4cc424; continue;
 }
 0x4cc424 => {
  { let v: u32 = 0xffffffccu32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cc3e6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cc3e6); }
 let mut pc: u32 = 0x4cc3e6;
 loop { match pc {
 0x4cc3e6 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cc3ea(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cc3ea); }
 let mut pc: u32 = 0x4cc3ea;
 loop { match pc {
 0x4cc3ea => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esp = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x4cc422; continue; }
  pc = 0x4cc3f9; continue;
 }
 0x4cc3f9 => {
  { let v = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4d5130u32); cpu.push(0x4cc40e); cpu.call(t);
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x4cc422; continue; }
  pc = 0x4cc412; continue;
 }
 0x4cc412 => {
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4d5064u32); cpu.push(0x4cc420); cpu.call(t);
  pc = 0x4cc424; continue;
 }
 0x4cc422 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4cc424; continue;
 }
 0x4cc424 => {
  { let v: u32 = 0xffffffccu32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cc436(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cc436); }
 let mut pc: u32 = 0x4cc436;
 loop { match pc {
 0x4cc436 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x5cu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = 0xffffffa4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4cc471; continue;
 }
 0x4cc471 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), 0x20u8); }
  if cpu.zf { pc = 0x4cc487; continue; }
  pc = 0x4cc478; continue;
 }
 0x4cc478 => {
  { cpu.sub8((cpu.ecx as u8), 0x9u8); }
  if cpu.zf { pc = 0x4cc487; continue; }
  pc = 0x4cc47d; continue;
 }
 0x4cc47d => {
  { cpu.sub8((cpu.ecx as u8), 0xau8); }
  if cpu.zf { pc = 0x4cc487; continue; }
  pc = 0x4cc482; continue;
 }
 0x4cc482 => {
  { cpu.sub8((cpu.ecx as u8), 0xdu8); }
  if !cpu.zf { pc = 0x4cc48a; continue; }
  pc = 0x4cc487; continue;
 }
 0x4cc487 => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x4cc471; continue;
 }
 0x4cc48a => {
  { let v = 0x4u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x4cc48d; continue;
 }
 0x4cc48d => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.eax, 0xbu32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x4cc710; continue; }
  pc = 0x4cc499; continue;
 }
 0x4cc499 => {
  pc = cpu.r32(0x4cc8d7u32.wrapping_add(cpu.eax.wrapping_mul(4))); continue;
 }
 0x4cc4a0 => {
  { cpu.sub8((cpu.ebx as u8), 0x31u8); }
  if (cpu.sf != cpu.of) { pc = 0x4cc4b1; continue; }
  pc = 0x4cc4a5; continue;
 }
 0x4cc4a5 => {
  { cpu.sub8((cpu.ebx as u8), 0x39u8); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4cc4b1; continue; }
  pc = 0x4cc4aa; continue;
 }
 0x4cc4aa => {
  { let v = 0x3u32; cpu.push(v); }
  pc = 0x4cc6ce; continue;
 }
 0x4cc4b1 => {
  { cpu.sub8((cpu.ebx as u8), cpu.r8(0x4fed50u32)); }
  if !cpu.zf { pc = 0x4cc4c0; continue; }
  pc = 0x4cc4b9; continue;
 }
 0x4cc4b9 => {
  { let v = 0x5u32; cpu.push(v); }
  pc = 0x4cc706; continue;
 }
 0x4cc4c0 => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, 0x2bu32); cpu.eax = v; }
  if cpu.zf { pc = 0x4cc4e6; continue; }
  pc = 0x4cc4c8; continue;
 }
 0x4cc4c8 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x4cc4da; continue; }
  pc = 0x4cc4cc; continue;
 }
 0x4cc4cc => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x3u32); cpu.eax = v; }
  if !cpu.zf { pc = 0x4cc7a9; continue; }
  pc = 0x4cc4d5; continue;
 }
 0x4cc4d5 => {
  pc = 0x4cc569; continue;
 }
 0x4cc4da => {
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = 0x8000u32; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x4cc48d; continue;
 }
 0x4cc4e6 => {
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x4cc48d; continue;
 }
 0x4cc4ef => {
  { cpu.sub8((cpu.ebx as u8), 0x31u8); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  if (cpu.sf != cpu.of) { pc = 0x4cc4fc; continue; }
  pc = 0x4cc4f7; continue;
 }
 0x4cc4f7 => {
  { cpu.sub8((cpu.ebx as u8), 0x39u8); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4cc4aa; continue; }
  pc = 0x4cc4fc; continue;
 }
 0x4cc4fc => {
  { cpu.sub8((cpu.ebx as u8), cpu.r8(0x4fed50u32)); }
  if cpu.zf { pc = 0x4cc5c4; continue; }
  pc = 0x4cc508; continue;
 }
 0x4cc508 => {
  { cpu.sub8((cpu.ebx as u8), 0x2bu8); }
  if cpu.zf { pc = 0x4cc53e; continue; }
  pc = 0x4cc50d; continue;
 }
 0x4cc50d => {
  { cpu.sub8((cpu.ebx as u8), 0x2du8); }
  if cpu.zf { pc = 0x4cc53e; continue; }
  pc = 0x4cc512; continue;
 }
 0x4cc512 => {
  { cpu.sub8((cpu.ebx as u8), 0x30u8); }
  if cpu.zf { pc = 0x4cc569; continue; }
  pc = 0x4cc517; continue;
 }
 0x4cc517 => {
  { cpu.sub8((cpu.ebx as u8), 0x43u8); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4cc7a9; continue; }
  pc = 0x4cc520; continue;
 }
 0x4cc520 => {
  { cpu.sub8((cpu.ebx as u8), 0x45u8); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4cc537; continue; }
  pc = 0x4cc525; continue;
 }
 0x4cc525 => {
  { cpu.sub8((cpu.ebx as u8), 0x63u8); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4cc7a9; continue; }
  pc = 0x4cc52e; continue;
 }
 0x4cc52e => {
  { cpu.sub8((cpu.ebx as u8), 0x65u8); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4cc7a9; continue; }
  pc = 0x4cc537; continue;
 }
 0x4cc537 => {
  { let v = 0x6u32; cpu.push(v); }
  pc = 0x4cc706; continue;
 }
 0x4cc53e => {
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = 0xbu32; cpu.push(v); }
  pc = 0x4cc706; continue;
 }
 0x4cc546 => {
  { cpu.sub8((cpu.ebx as u8), 0x31u8); }
  if (cpu.sf != cpu.of) { pc = 0x4cc554; continue; }
  pc = 0x4cc54b; continue;
 }
 0x4cc54b => {
  { cpu.sub8((cpu.ebx as u8), 0x39u8); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4cc4aa; continue; }
  pc = 0x4cc554; continue;
 }
 0x4cc554 => {
  { cpu.sub8((cpu.ebx as u8), cpu.r8(0x4fed50u32)); }
  if cpu.zf { pc = 0x4cc4b9; continue; }
  pc = 0x4cc560; continue;
 }
 0x4cc560 => {
  { cpu.sub8((cpu.ebx as u8), 0x30u8); }
  if !cpu.zf { pc = 0x4cc71e; continue; }
  pc = 0x4cc569; continue;
 }
 0x4cc569 => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  pc = 0x4cc48d; continue;
 }
 0x4cc570 => {
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4cc573; continue;
 }
 0x4cc573 => {
  { cpu.sub32(cpu.r32(0x4fed4cu32), cpu.edx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4cc58c; continue; }
  pc = 0x4cc57b; continue;
 }
 0x4cc57b => {
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4cc585); f_004c7e7b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  pc = 0x4cc59a; continue;
 }
 0x4cc58c => {
  { let v: u32 = cpu.r32(0x4feb40u32); cpu.ecx = v; }
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & cpu.esi; cpu.eax = v; }
  pc = 0x4cc59a; continue;
 }
 0x4cc59a => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4cc5bc; continue; }
  pc = 0x4cc59e; continue;
 }
 0x4cc59e => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x19u32); }
  if !cpu.cf { pc = 0x4cc5b4; continue; }
  pc = 0x4cc5a4; continue;
 }
 0x4cc5a4 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8).wrapping_sub(0x30u8); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4cc5b7; continue;
 }
 0x4cc5b4 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4cc5b7; continue;
 }
 0x4cc5b7 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x4cc573; continue;
 }
 0x4cc5bc => {
  { cpu.sub8((cpu.ebx as u8), cpu.r8(0x4fed50u32)); }
  if !cpu.zf { pc = 0x4cc62b; continue; }
  pc = 0x4cc5c4; continue;
 }
 0x4cc5c4 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x4cc48d; continue;
 }
 0x4cc5cb => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x4cc5e4; continue; }
  pc = 0x4cc5d7; continue;
 }
 0x4cc5d7 => {
  { cpu.sub8((cpu.ebx as u8), 0x30u8); }
  if !cpu.zf { pc = 0x4cc5e4; continue; }
  pc = 0x4cc5dc; continue;
 }
 0x4cc5dc => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x4cc5d7; continue;
 }
 0x4cc5e4 => {
  { cpu.sub32(cpu.r32(0x4fed4cu32), cpu.edx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4cc5fd; continue; }
  pc = 0x4cc5ec; continue;
 }
 0x4cc5ec => {
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4cc5f6); f_004c7e7b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  pc = 0x4cc60b; continue;
 }
 0x4cc5fd => {
  { let v: u32 = cpu.r32(0x4feb40u32); cpu.ecx = v; }
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & cpu.esi; cpu.eax = v; }
  pc = 0x4cc60b; continue;
 }
 0x4cc60b => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4cc62b; continue; }
  pc = 0x4cc60f; continue;
 }
 0x4cc60f => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x19u32); }
  if !cpu.cf { pc = 0x4cc626; continue; }
  pc = 0x4cc615; continue;
 }
 0x4cc615 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8).wrapping_sub(0x30u8); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4cc626; continue;
 }
 0x4cc626 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x4cc5e4; continue;
 }
 0x4cc62b => {
  { cpu.sub8((cpu.ebx as u8), 0x2bu8); }
  if cpu.zf { pc = 0x4cc53e; continue; }
  pc = 0x4cc634; continue;
 }
 0x4cc634 => {
  { cpu.sub8((cpu.ebx as u8), 0x2du8); }
  if cpu.zf { pc = 0x4cc53e; continue; }
  pc = 0x4cc63d; continue;
 }
 0x4cc63d => {
  pc = 0x4cc517; continue;
 }
 0x4cc642 => {
  { cpu.sub32(cpu.r32(0x4fed4cu32), cpu.edx); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4cc65e; continue; }
  pc = 0x4cc64d; continue;
 }
 0x4cc64d => {
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4cc657); f_004c7e7b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  pc = 0x4cc66c; continue;
 }
 0x4cc65e => {
  { let v: u32 = cpu.r32(0x4feb40u32); cpu.ecx = v; }
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & cpu.esi; cpu.eax = v; }
  pc = 0x4cc66c; continue;
 }
 0x4cc66c => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4cc71e; continue; }
  pc = 0x4cc674; continue;
 }
 0x4cc674 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x4cc6cf; continue;
 }
 0x4cc678 => {
  { let v: u32 = 0xfffffffeu32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { cpu.sub8((cpu.ebx as u8), 0x31u8); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  if (cpu.sf != cpu.of) { pc = 0x4cc688; continue; }
  pc = 0x4cc683; continue;
 }
 0x4cc683 => {
  { cpu.sub8((cpu.ebx as u8), 0x39u8); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4cc6cc; continue; }
  pc = 0x4cc688; continue;
 }
 0x4cc688 => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, 0x2bu32); cpu.eax = v; }
  if cpu.zf { pc = 0x4cc704; continue; }
  pc = 0x4cc690; continue;
 }
 0x4cc690 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x4cc6f8; continue; }
  pc = 0x4cc694; continue;
 }
 0x4cc694 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x3u32); cpu.eax = v; }
  if !cpu.zf { pc = 0x4cc7ac; continue; }
  pc = 0x4cc69d; continue;
 }
 0x4cc69d => {
  { let v = 0x8u32; cpu.push(v); }
  pc = 0x4cc706; continue;
 }
 0x4cc6a1 => {
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4cc6a4; continue;
 }
 0x4cc6a4 => {
  { cpu.sub8((cpu.ebx as u8), 0x30u8); }
  if !cpu.zf { pc = 0x4cc6ae; continue; }
  pc = 0x4cc6a9; continue;
 }
 0x4cc6a9 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x4cc6a4; continue;
 }
 0x4cc6ae => {
  { cpu.sub8((cpu.ebx as u8), 0x31u8); }
  if (cpu.sf != cpu.of) { pc = 0x4cc7a9; continue; }
  pc = 0x4cc6b7; continue;
 }
 0x4cc6b7 => {
  { cpu.sub8((cpu.ebx as u8), 0x39u8); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4cc7a9; continue; }
  pc = 0x4cc6c0; continue;
 }
 0x4cc6c0 => {
  pc = 0x4cc6cc; continue;
 }
 0x4cc6c2 => {
  { cpu.sub8((cpu.ebx as u8), 0x31u8); }
  if (cpu.sf != cpu.of) { pc = 0x4cc6d5; continue; }
  pc = 0x4cc6c7; continue;
 }
 0x4cc6c7 => {
  { cpu.sub8((cpu.ebx as u8), 0x39u8); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4cc6d5; continue; }
  pc = 0x4cc6cc; continue;
 }
 0x4cc6cc => {
  { let v = 0x9u32; cpu.push(v); }
  pc = 0x4cc6ce; continue;
 }
 0x4cc6ce => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x4cc6cf; continue;
 }
 0x4cc6cf => {
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  pc = 0x4cc48d; continue;
 }
 0x4cc6d5 => {
  { cpu.sub8((cpu.ebx as u8), 0x30u8); }
  if !cpu.zf { pc = 0x4cc71e; continue; }
  pc = 0x4cc6da; continue;
 }
 0x4cc6da => {
  pc = 0x4cc69d; continue;
 }
 0x4cc6dc => {
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x4cc70c; continue; }
  pc = 0x4cc6e2; continue;
 }
 0x4cc6e2 => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u32 = cpu.sub32(cpu.eax, 0x2bu32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x4cc704; continue; }
  pc = 0x4cc6f0; continue;
 }
 0x4cc6f0 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x4cc7ac; continue; }
  pc = 0x4cc6f8; continue;
 }
 0x4cc6f8 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v = 0x7u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x4cc48d; continue;
 }
 0x4cc704 => {
  { let v = 0x7u32; cpu.push(v); }
  pc = 0x4cc706; continue;
 }
 0x4cc706 => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x4cc48d; continue;
 }
 0x4cc70c => {
  { let v = 0xau32; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x4cc710; continue;
 }
 0x4cc710 => {
  { cpu.sub32(cpu.eax, 0xau32); }
  if cpu.zf { pc = 0x4cc7ae; continue; }
  pc = 0x4cc719; continue;
 }
 0x4cc719 => {
  pc = 0x4cc48d; continue;
 }
 0x4cc71e => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  pc = 0x4cc7ae; continue;
 }
 0x4cc726 => {
  { let v: u32 = 0x1u32; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x4cc72f; continue;
 }
 0x4cc72f => {
  { cpu.sub32(cpu.r32(0x4fed4cu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4cc747; continue; }
  pc = 0x4cc738; continue;
 }
 0x4cc738 => {
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4cc743); f_004c7e7b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4cc756; continue;
 }
 0x4cc747 => {
  { let v: u32 = cpu.r32(0x4feb40u32); cpu.ecx = v; }
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x4u32; cpu.eax = v; }
  pc = 0x4cc756; continue;
 }
 0x4cc756 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4cc776; continue; }
  pc = 0x4cc75a; continue;
 }
 0x4cc75a => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x1450u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4cc771; continue; }
  pc = 0x4cc76c; continue;
 }
 0x4cc76c => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x4cc72f; continue;
 }
 0x4cc771 => {
  { let v: u32 = 0x1451u32; cpu.esi = v; }
  pc = 0x4cc776; continue;
 }
 0x4cc776 => {
  { let v: u32 = cpu.esi; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4cc779; continue;
 }
 0x4cc779 => {
  { cpu.sub32(cpu.r32(0x4fed4cu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4cc791; continue; }
  pc = 0x4cc782; continue;
 }
 0x4cc782 => {
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4cc78d); f_004c7e7b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4cc7a0; continue;
 }
 0x4cc791 => {
  { let v: u32 = cpu.r32(0x4feb40u32); cpu.ecx = v; }
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x4u32; cpu.eax = v; }
  pc = 0x4cc7a0; continue;
 }
 0x4cc7a0 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4cc7a9; continue; }
  pc = 0x4cc7a4; continue;
 }
 0x4cc7a4 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x4cc779; continue;
 }
 0x4cc7a9 => {
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  pc = 0x4cc7ae; continue;
 }
 0x4cc7ac => {
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  pc = 0x4cc7ae; continue;
 }
 0x4cc7ae => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if cpu.zf { pc = 0x4cc896; continue; }
  pc = 0x4cc7bd; continue;
 }
 0x4cc7bd => {
  { let v = 0x18u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), cpu.eax); }
  if (cpu.cf || cpu.zf) { pc = 0x4cc7da; continue; }
  pc = 0x4cc7c5; continue;
 }
 0x4cc7c5 => {
  { cpu.sub8(cpu.r8(0xffffffbbu32.wrapping_add(cpu.ebp)), 0x5u8); }
  if (cpu.sf != cpu.of) { pc = 0x4cc7ce; continue; }
  pc = 0x4cc7cb; continue;
 }
 0x4cc7cb => {
  { let v: u8 = cpu.inc8(cpu.r8(0xffffffbbu32.wrapping_add(cpu.ebp))); cpu.w8(0xffffffbbu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4cc7ce; continue;
 }
 0x4cc7ce => {
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4cc7dd; continue;
 }
 0x4cc7da => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x4cc7dd; continue;
 }
 0x4cc7dd => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if (cpu.cf || cpu.zf) { pc = 0x4cc88c; continue; }
  pc = 0x4cc7e7; continue;
 }
 0x4cc7e7 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); }
  if !cpu.zf { pc = 0x4cc7f5; continue; }
  pc = 0x4cc7ed; continue;
 }
 0x4cc7ed => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4cc7e7; continue;
 }
 0x4cc7f5 => {
  { let v: u32 = 0xffffffc0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffa4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4cc805); f_004ce932(cpu);
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if (cpu.sf == cpu.of) { pc = 0x4cc814; continue; }
  pc = 0x4cc812; continue;
 }
 0x4cc812 => {
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  pc = 0x4cc814; continue;
 }
 0x4cc814 => {
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if !cpu.zf { pc = 0x4cc81f; continue; }
  pc = 0x4cc81c; continue;
 }
 0x4cc81c => {
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x18u32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  pc = 0x4cc81f; continue;
 }
 0x4cc81f => {
  { cpu.sub32(cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if !cpu.zf { pc = 0x4cc827; continue; }
  pc = 0x4cc824; continue;
 }
 0x4cc824 => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.r32(0x1cu32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  pc = 0x4cc827; continue;
 }
 0x4cc827 => {
  { cpu.sub32(cpu.eax, 0x1450u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4cc85e; continue; }
  pc = 0x4cc82e; continue;
 }
 0x4cc82e => {
  { let v: u32 = 0x1u32; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4cc835; continue;
 }
 0x4cc835 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  pc = 0x4cc841; continue;
 }
 0x4cc841 => {
  { cpu.sub32(cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x4cc8a7; continue; }
  pc = 0x4cc847; continue;
 }
 0x4cc847 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = 0x7fffu32; cpu.eax = v; }
  { let v: u32 = 0x80000000u32; cpu.esi = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = 0x2u32; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4cc8bc; continue;
 }
 0x4cc85e => {
  { cpu.sub32(cpu.eax, 0xffffebb0u32); }
  if (cpu.sf == cpu.of) { pc = 0x4cc86e; continue; }
  pc = 0x4cc865; continue;
 }
 0x4cc865 => {
  { let v: u32 = 0x1u32; cpu.w32(0xffffffd0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4cc835; continue;
 }
 0x4cc86e => {
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffc0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4cc87b); f_004ceeac(cpu);
  { let v: u32 = cpu.r32(0xffffffc0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffc2u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xffffffc6u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xffffffcau32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x4cc841; continue;
 }
 0x4cc88c => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x4cc841; continue;
 }
 0x4cc896 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = 0x4u32; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4cc8bc; continue;
 }
 0x4cc8a7 => {
  { cpu.sub32(cpu.r32(0xffffffd0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x4cc8bc; continue; }
  pc = 0x4cc8ad; continue;
 }
 0x4cc8ad => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4cc8bc; continue;
 }
 0x4cc8bc => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x6u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x2u32.wrapping_add(cpu.ecx), v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0xau32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cc950(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cc950); }
 let mut pc: u32 = 0x4cc950;
 loop { match pc {
 0x4cc950 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx); cpu.ecx = v; }
  pc = 0x4cc964; continue;
 }
 0x4cc964 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.or8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x4cc971; continue; }
  pc = 0x4cc96a; continue;
 }
 0x4cc96a => {
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let index = cpu.eax; let at = (0x0u32.wrapping_add(cpu.esp)).wrapping_add((((index as i32) >> 5) as u32).wrapping_mul(4)); let bit = index & 31; let a = cpu.r32(at); cpu.cf = (a >> bit) & 1 != 0; cpu.w32(at, a | (1 << bit)); }
  pc = 0x4cc964; continue;
 }
 0x4cc971 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  pc = 0x4cc974; continue;
 }
 0x4cc974 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.or8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x4cc984; continue; }
  pc = 0x4cc97a; continue;
 }
 0x4cc97a => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let index = cpu.eax; let at = (0x0u32.wrapping_add(cpu.esp)).wrapping_add((((index as i32) >> 5) as u32).wrapping_mul(4)); let bit = index & 31; let a = cpu.r32(at); cpu.cf = (a >> bit) & 1 != 0;  }
  if !cpu.cf { pc = 0x4cc974; continue; }
  pc = 0x4cc981; continue;
 }
 0x4cc981 => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.esi); cpu.eax = v; }
  pc = 0x4cc984; continue;
 }
 0x4cc984 => {
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cc98a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cc98a); }
 let mut pc: u32 = 0x4cc98a;
 loop { match pc {
 0x4cc98a => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d71f0u32; cpu.push(v); }
  { let v = 0x4c69c4u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x30u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x9b3eccu32), cpu.ebx); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  if !cpu.zf { pc = 0x4cc9fd; continue; }
  pc = 0x4cc9bd; continue;
 }
 0x4cc9bd => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x4d6b00u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x4d50d8u32); cpu.push(0x4cc9ce); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4cc9da; continue; }
  pc = 0x4cc9d2; continue;
 }
 0x4cc9d2 => {
  { let v: u32 = cpu.edi; cpu.w32(0x9b3eccu32, v); }
  pc = 0x4cc9fd; continue;
 }
 0x4cc9da => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x4d6afcu32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x4d5058u32); cpu.push(0x4cc9eb); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4ccbf3; continue; }
  pc = 0x4cc9f3; continue;
 }
 0x4cc9f3 => {
  { let v: u32 = 0x2u32; cpu.w32(0x9b3eccu32, v); }
  pc = 0x4cc9fd; continue;
 }
 0x4cc9fd => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4cca14; continue; }
  pc = 0x4cca04; continue;
 }
 0x4cca04 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4cca0d); f_004ccc07(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4cca14; continue;
 }
 0x4cca14 => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4cca29; continue; }
  pc = 0x4cca19; continue;
 }
 0x4cca19 => {
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4cca24); f_004ccc07(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4cca29; continue;
 }
 0x4cca29 => {
  { let v: u32 = cpu.r32(0x9b3eccu32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x4cca4e; continue; }
  pc = 0x4cca33; continue;
 }
 0x4cca33 => {
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4d5058u32); cpu.push(0x4cca49); cpu.call(t);
  pc = 0x4ccbf5; continue;
 }
 0x4cca4e => {
  { cpu.sub32(cpu.eax, cpu.edi); }
  if !cpu.zf { pc = 0x4ccbf3; continue; }
  pc = 0x4cca56; continue;
 }
 0x4cca56 => {
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if !cpu.zf { pc = 0x4cca63; continue; }
  pc = 0x4cca5b; continue;
 }
 0x4cca5b => {
  { let v: u32 = cpu.r32(0x9b3c40u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4cca63; continue;
 }
 0x4cca63 => {
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x4cca70; continue; }
  pc = 0x4cca67; continue;
 }
 0x4cca67 => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if !cpu.zf { pc = 0x4ccb08; continue; }
  pc = 0x4cca70; continue;
 }
 0x4cca70 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x1cu32.wrapping_add(cpu.ebp))); }
  if !cpu.zf { pc = 0x4cca7d; continue; }
  pc = 0x4cca75; continue;
 }
 0x4cca75 => {
  { let v = 0x2u32; cpu.push(v); }
  pc = 0x4cca77; continue;
 }
 0x4cca77 => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x4ccbf5; continue;
 }
 0x4cca7d => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.ebp)), cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4cca89; continue; }
  pc = 0x4cca82; continue;
 }
 0x4cca82 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x4ccbf5; continue;
 }
 0x4cca89 => {
  { cpu.sub32(cpu.esi, cpu.edi); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4ccace; continue; }
  pc = 0x4cca8d; continue;
 }
 0x4cca8d => {
  { let v: u32 = 0xffffffc4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4d505cu32); cpu.push(0x4cca9a); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4ccbf3; continue; }
  pc = 0x4ccaa2; continue;
 }
 0x4ccaa2 => {
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4ccad2; continue; }
  pc = 0x4ccaa6; continue;
 }
 0x4ccaa6 => {
  { cpu.sub32(cpu.r32(0xffffffc4u32.wrapping_add(cpu.ebp)), 0x2u32); }
  if cpu.cf { pc = 0x4ccace; continue; }
  pc = 0x4ccaac; continue;
 }
 0x4ccaac => {
  { let v: u32 = 0xffffffcau32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0xffffffcau32.wrapping_add(cpu.ebp)), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x4ccace; continue; }
  pc = 0x4ccab4; continue;
 }
 0x4ccab4 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x4ccace; continue; }
  pc = 0x4ccabb; continue;
 }
 0x4ccabb => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), cpu.r8(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.cf { pc = 0x4ccac8; continue; }
  pc = 0x4ccac4; continue;
 }
 0x4ccac4 => {
  { cpu.sub8((cpu.ecx as u8), (cpu.edx as u8)); }
  if (cpu.cf || cpu.zf) { pc = 0x4cca75; continue; }
  pc = 0x4ccac8; continue;
 }
 0x4ccac8 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x4ccab4; continue; }
  pc = 0x4ccace; continue;
 }
 0x4ccace => {
  { let v = 0x3u32; cpu.push(v); }
  pc = 0x4cca77; continue;
 }
 0x4ccad2 => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4ccb08; continue; }
  pc = 0x4ccad7; continue;
 }
 0x4ccad7 => {
  { cpu.sub32(cpu.r32(0xffffffc4u32.wrapping_add(cpu.ebp)), 0x2u32); }
  if cpu.cf { pc = 0x4cca82; continue; }
  pc = 0x4ccadd; continue;
 }
 0x4ccadd => {
  { let v: u32 = 0xffffffcau32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0xffffffcau32.wrapping_add(cpu.ebp)), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x4cca82; continue; }
  pc = 0x4ccae5; continue;
 }
 0x4ccae5 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x4cca82; continue; }
  pc = 0x4ccaec; continue;
 }
 0x4ccaec => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), cpu.r8(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.cf { pc = 0x4ccafd; continue; }
  pc = 0x4ccaf5; continue;
 }
 0x4ccaf5 => {
  { cpu.sub8((cpu.ecx as u8), (cpu.edx as u8)); }
  if (cpu.cf || cpu.zf) { pc = 0x4cca75; continue; }
  pc = 0x4ccafd; continue;
 }
 0x4ccafd => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x4ccae5; continue; }
  pc = 0x4ccb03; continue;
 }
 0x4ccb03 => {
  pc = 0x4cca82; continue;
 }
 0x4ccb08 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x9u32; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4d5130u32); cpu.push(0x4ccb19); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x4ccbf3; continue; }
  pc = 0x4ccb24; continue;
 }
 0x4ccb24 => {
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x3u32); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) & 0xfcu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.push(0x4ccb33); f_004c2920(cpu);
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4ccb57; continue;
 }
 0x4ccb57 => {
  { cpu.sub32(cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if cpu.zf { pc = 0x4ccbf3; continue; }
  pc = 0x4ccb60; continue;
 }
 0x4ccb60 => {
  { let v = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.r32(0x4d5130u32); cpu.esi = v; }
  let t = cpu.esi; cpu.push(0x4ccb76); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4ccbf3; continue; }
  pc = 0x4ccb7a; continue;
 }
 0x4ccb7a => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x9u32; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.esi; cpu.push(0x4ccb89); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x4ccbf3; continue; }
  pc = 0x4ccb92; continue;
 }
 0x4ccb92 => {
  { let v: u32 = cpu.edi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x3u32); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) & 0xfcu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.push(0x4ccba2); f_004c2920(cpu);
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp; cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4ccbc2; continue;
 }
 0x4ccbc2 => {
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x4ccbf3; continue; }
  pc = 0x4ccbc6; continue;
 }
 0x4ccbc6 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4d5130u32); cpu.push(0x4ccbd9); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4ccbf3; continue; }
  pc = 0x4ccbdd; continue;
 }
 0x4ccbdd => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4d50d8u32); cpu.push(0x4ccbf1); cpu.call(t);
  pc = 0x4ccbf5; continue;
 }
 0x4ccbf3 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4ccbf5; continue;
 }
 0x4ccbf5 => {
  { let v: u32 = 0xffffffb4u32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004ccb41(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4ccb41); }
 let mut pc: u32 = 0x4ccb41;
 loop { match pc {
 0x4ccb41 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004ccb45(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4ccb45); }
 let mut pc: u32 = 0x4ccb45;
 loop { match pc {
 0x4ccb45 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esp = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.sub32(cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if cpu.zf { pc = 0x4ccbf3; continue; }
  pc = 0x4ccb60; continue;
 }
 0x4ccb60 => {
  { let v = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.r32(0x4d5130u32); cpu.esi = v; }
  let t = cpu.esi; cpu.push(0x4ccb76); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4ccbf3; continue; }
  pc = 0x4ccb7a; continue;
 }
 0x4ccb7a => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x9u32; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.esi; cpu.push(0x4ccb89); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x4ccbf3; continue; }
  pc = 0x4ccb92; continue;
 }
 0x4ccb92 => {
  { let v: u32 = cpu.edi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x3u32); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) & 0xfcu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.push(0x4ccba2); f_004c2920(cpu);
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp; cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4ccbc2; continue;
 }
 0x4ccbc2 => {
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x4ccbf3; continue; }
  pc = 0x4ccbc6; continue;
 }
 0x4ccbc6 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4d5130u32); cpu.push(0x4ccbd9); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4ccbf3; continue; }
  pc = 0x4ccbdd; continue;
 }
 0x4ccbdd => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4d50d8u32); cpu.push(0x4ccbf1); cpu.call(t);
  pc = 0x4ccbf5; continue;
 }
 0x4ccbf3 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4ccbf5; continue;
 }
 0x4ccbf5 => {
  { let v: u32 = 0xffffffb4u32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004ccbb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4ccbb0); }
 let mut pc: u32 = 0x4ccbb0;
 loop { match pc {
 0x4ccbb0 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004ccbb4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4ccbb4); }
 let mut pc: u32 = 0x4ccbb4;
 loop { match pc {
 0x4ccbb4 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esp = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x4ccbf3; continue; }
  pc = 0x4ccbc6; continue;
 }
 0x4ccbc6 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4d5130u32); cpu.push(0x4ccbd9); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4ccbf3; continue; }
  pc = 0x4ccbdd; continue;
 }
 0x4ccbdd => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4d50d8u32); cpu.push(0x4ccbf1); cpu.call(t);
  pc = 0x4ccbf5; continue;
 }
 0x4ccbf3 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4ccbf5; continue;
 }
 0x4ccbf5 => {
  { let v: u32 = 0xffffffb4u32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004ccc07(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4ccc07); }
 let mut pc: u32 = 0x4ccc07;
 loop { match pc {
 0x4ccc07 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.edx); cpu.ecx = v; }
  if cpu.zf { pc = 0x4ccc24; continue; }
  pc = 0x4ccc17; continue;
 }
 0x4ccc17 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); }
  if cpu.zf { pc = 0x4ccc24; continue; }
  pc = 0x4ccc1c; continue;
 }
 0x4ccc1c => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x4ccc17; continue; }
  pc = 0x4ccc24; continue;
 }
 0x4ccc24 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  if !cpu.zf { pc = 0x4ccc2f; continue; }
  pc = 0x4ccc2a; continue;
 }
 0x4ccc2a => {
  { let v: u32 = cpu.sub32(cpu.eax, cpu.r32(0x4u32.wrapping_add(cpu.esp))); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4ccc2f => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004ccc32(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4ccc32); }
 let mut pc: u32 = 0x4ccc32;
 loop { match pc {
 0x4ccc32 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x19u32; cpu.push(v); }
  cpu.push(0x4ccc42); f_004c5a9a(cpu);
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4ccc4a); f_004ccddf(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub32(cpu.ebx, cpu.r32(0xd3e54cu32)); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x4ccc60; continue; }
  pc = 0x4ccc59; continue;
 }
 0x4ccc59 => {
  { let v: u32 = cpu.xor32(cpu.esi, cpu.esi); cpu.esi = v; }
  pc = 0x4ccdd0; continue;
 }
 0x4ccc60 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x4ccdbe; continue; }
  pc = 0x4ccc68; continue;
 }
 0x4ccc68 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = 0x4ff498u32; cpu.eax = v; }
  pc = 0x4ccc6f; continue;
 }
 0x4ccc6f => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), cpu.ebx); }
  if cpu.zf { pc = 0x4ccce7; continue; }
  pc = 0x4ccc73; continue;
 }
 0x4ccc73 => {
  { let v: u32 = cpu.eax.wrapping_add(0x30u32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { cpu.sub32(cpu.eax, 0x4ff588u32); }
  if (cpu.sf != cpu.of) { pc = 0x4ccc6f; continue; }
  pc = 0x4ccc7e; continue;
 }
 0x4ccc7e => {
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x4d505cu32); cpu.push(0x4ccc89); cpu.call(t);
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if !cpu.zf { pc = 0x4ccdb5; continue; }
  pc = 0x4ccc94; continue;
 }
 0x4ccc94 => {
  { let v = 0x40u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xd3e764u32) & 0x0u32; cpu.w32(0xd3e764u32, v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0xd3e660u32; cpu.edi = v; }
  { cpu.sub32(cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)), cpu.esi); }
  { cpu.stos(4, true); }
  { cpu.stos(1, false); }
  { let v: u32 = cpu.ebx; cpu.w32(0xd3e54cu32, v); }
  if (cpu.cf || cpu.zf) { pc = 0x4ccda2; continue; }
  pc = 0x4cccb7; continue;
 }
 0x4cccb7 => {
  { cpu.sub8(cpu.r8(0xffffffeeu32.wrapping_add(cpu.ebp)), 0x0u8); }
  if cpu.zf { pc = 0x4ccd7d; continue; }
  pc = 0x4cccc1; continue;
 }
 0x4cccc1 => {
  { let v: u32 = 0xffffffefu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x4cccc4; continue;
 }
 0x4cccc4 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x4ccd7d; continue; }
  pc = 0x4cccce; continue;
 }
 0x4cccce => {
  { let v: u32 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ecx)) as u32; cpu.eax = v; }
  { let v: u32 = (cpu.edx as u8) as u32; cpu.edx = v; }
  pc = 0x4cccd5; continue;
 }
 0x4cccd5 => {
  { cpu.sub32(cpu.eax, cpu.edx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x4ccd71; continue; }
  pc = 0x4cccdd; continue;
 }
 0x4cccdd => {
  { let v: u8 = cpu.r8(0xd3e661u32.wrapping_add(cpu.eax)) | 0x4u8; cpu.w8(0xd3e661u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x4cccd5; continue;
 }
 0x4ccce7 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = 0x40u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0xd3e660u32; cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.edx.wrapping_mul(2)); cpu.esi = v; }
  { cpu.stos(4, true); }
  { let v: u32 = cpu.shl32(cpu.esi, 4u32); cpu.esi = v; }
  { cpu.stos(1, false); }
  { let v: u32 = 0x4ff4a8u32.wrapping_add(cpu.esi); cpu.ebx = v; }
  pc = 0x4ccd04; continue;
 }
 0x4ccd04 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ebx)), 0x0u8); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  if cpu.zf { pc = 0x4ccd37; continue; }
  pc = 0x4ccd0b; continue;
 }
 0x4ccd0b => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x4ccd37; continue; }
  pc = 0x4ccd12; continue;
 }
 0x4ccd12 => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)) as u32; cpu.eax = v; }
  { let v: u32 = (cpu.edx as u8) as u32; cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if (!cpu.cf && !cpu.zf) { pc = 0x4ccd30; continue; }
  pc = 0x4ccd1c; continue;
 }
 0x4ccd1c => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x4ff490u32.wrapping_add(cpu.edx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  pc = 0x4ccd25; continue;
 }
 0x4ccd25 => {
  { let v: u8 = cpu.r8(0xd3e661u32.wrapping_add(cpu.eax)) | (cpu.edx as u8); cpu.w8(0xd3e661u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if (cpu.cf || cpu.zf) { pc = 0x4ccd25; continue; }
  pc = 0x4ccd30; continue;
 }
 0x4ccd30 => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), 0x0u8); }
  if !cpu.zf { pc = 0x4ccd0b; continue; }
  pc = 0x4ccd37; continue;
 }
 0x4ccd37 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx.wrapping_add(0x8u32); cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x4u32); }
  if cpu.cf { pc = 0x4ccd04; continue; }
  pc = 0x4ccd43; continue;
 }
 0x4ccd43 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.w32(0xd3e55cu32, v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xd3e54cu32, v); }
  cpu.push(0x4ccd5b); f_004cce29(cpu);
  { let v: u32 = 0x4ff49cu32.wrapping_add(cpu.esi); cpu.esi = v; }
  { let v: u32 = 0xd3e550u32; cpu.edi = v; }
  { cpu.movs(4, false); }
  { cpu.movs(4, false); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xd3e764u32, v); }
  { cpu.movs(4, false); }
  pc = 0x4ccdc3; continue;
 }
 0x4ccd71 => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub8(cpu.r8(0xffffffffu32.wrapping_add(cpu.ecx)), 0x0u8); }
  if !cpu.zf { pc = 0x4cccc4; continue; }
  pc = 0x4ccd7d; continue;
 }
 0x4ccd7d => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x4ccd7f; continue;
 }
 0x4ccd7f => {
  { let v: u8 = cpu.r8(0xd3e661u32.wrapping_add(cpu.eax)) | 0x8u8; cpu.w8(0xd3e661u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffu32); }
  if cpu.cf { pc = 0x4ccd7f; continue; }
  pc = 0x4ccd8e; continue;
 }
 0x4ccd8e => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4ccd94); f_004cce29(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xd3e764u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xd3e55cu32, v); }
  pc = 0x4ccda9; continue;
 }
 0x4ccda2 => {
  { let v: u32 = cpu.r32(0xd3e55cu32) & 0x0u32; cpu.w32(0xd3e55cu32, v); }
  pc = 0x4ccda9; continue;
 }
 0x4ccda9 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0xd3e550u32; cpu.edi = v; }
  { cpu.stos(4, false); }
  { cpu.stos(4, false); }
  { cpu.stos(4, false); }
  pc = 0x4ccdc3; continue;
 }
 0x4ccdb5 => {
  { cpu.sub32(cpu.r32(0x9b3ed0u32), 0x0u32); }
  if cpu.zf { pc = 0x4ccdcd; continue; }
  pc = 0x4ccdbe; continue;
 }
 0x4ccdbe => {
  cpu.push(0x4ccdc3); f_004cce5c(cpu);
  pc = 0x4ccdc3; continue;
 }
 0x4ccdc3 => {
  cpu.push(0x4ccdc8); f_004cce85(cpu);
  pc = 0x4ccc59; continue;
 }
 0x4ccdcd => {
  { let v: u32 = cpu.or32(cpu.esi, 0xffffffffu32); cpu.esi = v; }
  pc = 0x4ccdd0; continue;
 }
 0x4ccdd0 => {
  { let v = 0x19u32; cpu.push(v); }
  cpu.push(0x4ccdd7); f_004c5afb(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004ccddf(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4ccddf); }
 let mut pc: u32 = 0x4ccddf;
 loop { match pc {
 0x4ccddf => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x9b3ed0u32) & 0x0u32; cpu.w32(0x9b3ed0u32, v); }
  { cpu.sub32(cpu.eax, 0xfffffffeu32); }
  if !cpu.zf { pc = 0x4ccdff; continue; }
  pc = 0x4ccdef; continue;
 }
 0x4ccdef => {
  { let v: u32 = 0x1u32; cpu.w32(0x9b3ed0u32, v); }
  pc = cpu.r32(0x4d5090u32); continue;
 }
 0x4ccdff => {
  { cpu.sub32(cpu.eax, 0xfffffffdu32); }
  if !cpu.zf { pc = 0x4cce14; continue; }
  pc = 0x4cce04; continue;
 }
 0x4cce04 => {
  { let v: u32 = 0x1u32; cpu.w32(0x9b3ed0u32, v); }
  pc = cpu.r32(0x4d50dcu32); continue;
 }
 0x4cce14 => {
  { cpu.sub32(cpu.eax, 0xfffffffcu32); }
  if !cpu.zf { pc = 0x4cce28; continue; }
  pc = 0x4cce19; continue;
 }
 0x4cce19 => {
  { let v: u32 = cpu.r32(0x9b3c40u32); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x9b3ed0u32, v); }
  pc = 0x4cce28; continue;
 }
 0x4cce28 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cce29(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cce29); }
 let mut pc: u32 = 0x4cce29;
 loop { match pc {
 0x4cce29 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, 0x3a4u32); cpu.eax = v; }
  if cpu.zf { pc = 0x4cce56; continue; }
  pc = 0x4cce34; continue;
 }
 0x4cce34 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x4u32); cpu.eax = v; }
  if cpu.zf { pc = 0x4cce50; continue; }
  pc = 0x4cce39; continue;
 }
 0x4cce39 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0xdu32); cpu.eax = v; }
  if cpu.zf { pc = 0x4cce4a; continue; }
  pc = 0x4cce3e; continue;
 }
 0x4cce3e => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x4cce44; continue; }
  pc = 0x4cce41; continue;
 }
 0x4cce41 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4cce44 => {
  { let v: u32 = 0x404u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4cce4a => {
  { let v: u32 = 0x412u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4cce50 => {
  { let v: u32 = 0x804u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4cce56 => {
  { let v: u32 = 0x411u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cce5c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cce5c); }
 let mut pc: u32 = 0x4cce5c;
 loop { match pc {
 0x4cce5c => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x40u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0xd3e660u32; cpu.edi = v; }
  { cpu.stos(4, true); }
  { cpu.stos(1, false); }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = 0xd3e550u32; cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xd3e54cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xd3e55cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xd3e764u32, v); }
  { cpu.stos(4, false); }
  { cpu.stos(4, false); }
  { cpu.stos(4, false); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cce85(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cce85); }
 let mut pc: u32 = 0x4cce85;
 loop { match pc {
 0x4cce85 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x514u32); cpu.esp = v; }
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xd3e54cu32); cpu.push(v); }
  let t = cpu.r32(0x4d505cu32); cpu.push(0x4cce9f); cpu.call(t);
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x4ccfbe; continue; }
  pc = 0x4ccea8; continue;
 }
 0x4ccea8 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x100u32; cpu.esi = v; }
  pc = 0x4cceaf; continue;
 }
 0x4cceaf => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xfffffeecu32.wrapping_add(cpu.ebp).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.cf { pc = 0x4cceaf; continue; }
  pc = 0x4ccebb; continue;
 }
 0x4ccebb => {
  { let v: u8 = cpu.r8(0xfffffff2u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = 0x20u8; cpu.w8(0xfffffeecu32.wrapping_add(cpu.ebp), v); }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x4ccf00; continue; }
  pc = 0x4ccec9; continue;
 }
 0x4ccec9 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0xfffffff3u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  pc = 0x4ccece; continue;
 }
 0x4ccece => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.edx)) as u32; cpu.ecx = v; }
  { let v: u32 = (cpu.eax as u8) as u32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x4ccef5; continue; }
  pc = 0x4cced8; continue;
 }
 0x4cced8 => {
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.eax); cpu.ecx = v; }
  { let v: u32 = 0xfffffeecu32.wrapping_add(cpu.ebp).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = 0x20202020u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.stos(4, true); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.stos(1, true); }
  pc = 0x4ccef5; continue;
 }
 0x4ccef5 => {
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.edx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if !cpu.zf { pc = 0x4ccece; continue; }
  pc = 0x4ccefe; continue;
 }
 0x4ccefe => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x4ccf00; continue;
 }
 0x4ccf00 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0xfffffaecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.r32(0xd3e764u32); cpu.push(v); }
  { let v = cpu.r32(0xd3e54cu32); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffeecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x4ccf24); f_004cc2ed(cpu);
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0xfffffdecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.r32(0xd3e54cu32); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffeecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0xd3e764u32); cpu.push(v); }
  cpu.push(0x4ccf48); f_004c7fa3(cpu);
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0xfffffcecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.r32(0xd3e54cu32); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffeecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x200u32; cpu.push(v); }
  { let v = cpu.r32(0xd3e764u32); cpu.push(v); }
  cpu.push(0x4ccf70); f_004c7fa3(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x5cu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0xfffffaecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x4ccf7b; continue;
 }
 0x4ccf7b => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { cpu.and8((cpu.edx as u8), 0x1u8); }
  if cpu.zf { pc = 0x4ccf99; continue; }
  pc = 0x4ccf83; continue;
 }
 0x4ccf83 => {
  { let v: u8 = cpu.r8(0xd3e661u32.wrapping_add(cpu.eax)) | 0x10u8; cpu.w8(0xd3e661u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0xfffffdecu32.wrapping_add(cpu.ebp).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  pc = 0x4ccf91; continue;
 }
 0x4ccf91 => {
  { let v: u8 = (cpu.edx as u8); cpu.w8(0xd3e560u32.wrapping_add(cpu.eax), v); }
  pc = 0x4ccfb5; continue;
 }
 0x4ccf99 => {
  { cpu.and8((cpu.edx as u8), 0x2u8); }
  if cpu.zf { pc = 0x4ccfae; continue; }
  pc = 0x4ccf9e; continue;
 }
 0x4ccf9e => {
  { let v: u8 = cpu.r8(0xd3e661u32.wrapping_add(cpu.eax)) | 0x20u8; cpu.w8(0xd3e661u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0xfffffcecu32.wrapping_add(cpu.ebp).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  pc = 0x4ccf91; continue;
 }
 0x4ccfae => {
  { let v: u8 = cpu.r8(0xd3e560u32.wrapping_add(cpu.eax)) & 0x0u8; cpu.w8(0xd3e560u32.wrapping_add(cpu.eax), v); }
  pc = 0x4ccfb5; continue;
 }
 0x4ccfb5 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.cf { pc = 0x4ccf7b; continue; }
  pc = 0x4ccfbc; continue;
 }
 0x4ccfbc => {
  pc = 0x4cd007; continue;
 }
 0x4ccfbe => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x100u32; cpu.esi = v; }
  pc = 0x4ccfc5; continue;
 }
 0x4ccfc5 => {
  { cpu.sub32(cpu.eax, 0x41u32); }
  if cpu.cf { pc = 0x4ccfe3; continue; }
  pc = 0x4ccfca; continue;
 }
 0x4ccfca => {
  { cpu.sub32(cpu.eax, 0x5au32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x4ccfe3; continue; }
  pc = 0x4ccfcf; continue;
 }
 0x4ccfcf => {
  { let v: u8 = cpu.r8(0xd3e661u32.wrapping_add(cpu.eax)) | 0x10u8; cpu.w8(0xd3e661u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8).wrapping_add(0x20u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  pc = 0x4ccfdb; continue;
 }
 0x4ccfdb => {
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xd3e560u32.wrapping_add(cpu.eax), v); }
  pc = 0x4cd002; continue;
 }
 0x4ccfe3 => {
  { cpu.sub32(cpu.eax, 0x61u32); }
  if cpu.cf { pc = 0x4ccffb; continue; }
  pc = 0x4ccfe8; continue;
 }
 0x4ccfe8 => {
  { cpu.sub32(cpu.eax, 0x7au32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x4ccffb; continue; }
  pc = 0x4ccfed; continue;
 }
 0x4ccfed => {
  { let v: u8 = cpu.r8(0xd3e661u32.wrapping_add(cpu.eax)) | 0x20u8; cpu.w8(0xd3e661u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8).wrapping_sub(0x20u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  pc = 0x4ccfdb; continue;
 }
 0x4ccffb => {
  { let v: u8 = cpu.r8(0xd3e560u32.wrapping_add(cpu.eax)) & 0x0u8; cpu.w8(0xd3e560u32.wrapping_add(cpu.eax), v); }
  pc = 0x4cd002; continue;
 }
 0x4cd002 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.cf { pc = 0x4ccfc5; continue; }
  pc = 0x4cd007; continue;
 }
 0x4cd007 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cd00a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cd00a); }
 let mut pc: u32 = 0x4cd00a;
 loop { match pc {
 0x4cd00a => {
  { cpu.sub32(cpu.r32(0xd3f8d4u32), 0x0u32); }
  if !cpu.zf { pc = 0x4cd025; continue; }
  pc = 0x4cd013; continue;
 }
 0x4cd013 => {
  { let v = 0xfffffffdu32; cpu.push(v); }
  cpu.push(0x4cd01a); f_004ccc32(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.w32(0xd3f8d4u32, v); }
  pc = 0x4cd025; continue;
 }
 0x4cd025 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cd026(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cd026); }
 let mut pc: u32 = 0x4cd026;
 loop { match pc {
 0x4cd026 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), cpu.edi); }
  if cpu.zf { pc = 0x4cd08a; continue; }
  pc = 0x4cd035; continue;
 }
 0x4cd035 => {
  { let v = 0x3du32; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4cd03f); f_004cf1f1(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub32(cpu.esi, cpu.edi); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x4cd08a; continue; }
  pc = 0x4cd04a; continue;
 }
 0x4cd04a => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), cpu.esi); }
  if cpu.zf { pc = 0x4cd08a; continue; }
  pc = 0x4cd04f; continue;
 }
 0x4cd04f => {
  { let v: u32 = cpu.r32(0x9b3b88u32); cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub8(cpu.r8(0x1u32.wrapping_add(cpu.esi)), (cpu.ebx as u8)); }
  { let v: u8 = (cpu.zf) as u8; cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { cpu.sub32(cpu.eax, cpu.r32(0x9b3b8cu32)); }
  if !cpu.zf { pc = 0x4cd070; continue; }
  pc = 0x4cd064; continue;
 }
 0x4cd064 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4cd06a); f_004cd205(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x9b3b88u32, v); }
  pc = 0x4cd070; continue;
 }
 0x4cd070 => {
  { cpu.sub32(cpu.eax, cpu.edi); }
  if !cpu.zf { pc = 0x4cd0c8; continue; }
  pc = 0x4cd074; continue;
 }
 0x4cd074 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), cpu.edi); }
  if cpu.zf { pc = 0x4cd092; continue; }
  pc = 0x4cd079; continue;
 }
 0x4cd079 => {
  { cpu.sub32(cpu.r32(0x9b3b90u32), cpu.edi); }
  if cpu.zf { pc = 0x4cd092; continue; }
  pc = 0x4cd081; continue;
 }
 0x4cd081 => {
  cpu.push(0x4cd086); f_004c8206(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4cd0c8; continue; }
  pc = 0x4cd08a; continue;
 }
 0x4cd08a => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x4cd08d; continue;
 }
 0x4cd08d => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4cd092 => {
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if !cpu.zf { pc = 0x4cd1a6; continue; }
  pc = 0x4cd09a; continue;
 }
 0x4cd09a => {
  { let v = 0x4u32; cpu.push(v); }
  cpu.push(0x4cd0a1); f_004c3a16(cpu);
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x9b3b88u32, v); }
  if cpu.zf { pc = 0x4cd08a; continue; }
  pc = 0x4cd0ab; continue;
 }
 0x4cd0ab => {
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { cpu.sub32(cpu.r32(0x9b3b90u32), cpu.edi); }
  if !cpu.zf { pc = 0x4cd0c8; continue; }
  pc = 0x4cd0b5; continue;
 }
 0x4cd0b5 => {
  { let v = 0x4u32; cpu.push(v); }
  cpu.push(0x4cd0bc); f_004c3a16(cpu);
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x9b3b90u32, v); }
  if cpu.zf { pc = 0x4cd08a; continue; }
  pc = 0x4cd0c6; continue;
 }
 0x4cd0c6 => {
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4cd0c8; continue;
 }
 0x4cd0c8 => {
  { let v: u32 = cpu.esi.wrapping_sub(cpu.r32(0x8u32.wrapping_add(cpu.ebp))); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x9b3b88u32); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4cd0dd); f_004cd1ad(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if (cpu.sf != cpu.of) { pc = 0x4cd128; continue; }
  pc = 0x4cd0e5; continue;
 }
 0x4cd0e5 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), 0x0u32); }
  if cpu.zf { pc = 0x4cd128; continue; }
  pc = 0x4cd0ea; continue;
 }
 0x4cd0ea => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x4cd120; continue; }
  pc = 0x4cd0ee; continue;
 }
 0x4cd0ee => {
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.edi = v; }
  cpu.push(0x4cd0f9); f_004c377e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4cd0fa; continue;
 }
 0x4cd0fa => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), 0x0u32); }
  if cpu.zf { pc = 0x4cd10a; continue; }
  pc = 0x4cd0ff; continue;
 }
 0x4cd0ff => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  pc = 0x4cd0fa; continue;
 }
 0x4cd10a => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4cd118); f_004c4f20(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x4cd15a; continue; }
  pc = 0x4cd11e; continue;
 }
 0x4cd11e => {
  pc = 0x4cd155; continue;
 }
 0x4cd120 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.esi.wrapping_mul(4)), v); }
  pc = 0x4cd15a; continue;
 }
 0x4cd128 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { pc = 0x4cd1a6; continue; }
  pc = 0x4cd12c; continue;
 }
 0x4cd12c => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.sf == cpu.of) { pc = 0x4cd132; continue; }
  pc = 0x4cd130; continue;
 }
 0x4cd130 => {
  { let v: u32 = cpu.neg32(cpu.esi); cpu.esi = v; }
  pc = 0x4cd132; continue;
 }
 0x4cd132 => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.esi.wrapping_mul(4)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4cd140); f_004c4f20(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x4cd08a; continue; }
  pc = 0x4cd14a; continue;
 }
 0x4cd14a => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))) & 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4)), v); }
  pc = 0x4cd155; continue;
 }
 0x4cd155 => {
  { let v: u32 = cpu.eax; cpu.w32(0x9b3b88u32, v); }
  pc = 0x4cd15a; continue;
 }
 0x4cd15a => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x4cd1a6; continue; }
  pc = 0x4cd160; continue;
 }
 0x4cd160 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4cd168); f_004c7e00(cpu);
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4cd170); f_004c3a16(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x4cd1a6; continue; }
  pc = 0x4cd178; continue;
 }
 0x4cd178 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4cd181); f_004ca6c0(cpu);
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.r32(0x8u32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) & 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.sbb32(cpu.ebx, cpu.ebx); cpu.ebx = v; }
  { let v: u32 = !cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.ebx & cpu.eax; cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x4d51c4u32); cpu.push(0x4cd19f); cpu.call(t);
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4cd1a5); f_004c377e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4cd1a6; continue;
 }
 0x4cd1a6 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4cd08d; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cd1ad(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cd1ad); }
 let mut pc: u32 = 0x4cd1ad;
 loop { match pc {
 0x4cd1ad => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x9b3b88u32); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4cd1e8; continue; }
  pc = 0x4cd1bb; continue;
 }
 0x4cd1bb => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  pc = 0x4cd1bf; continue;
 }
 0x4cd1bf => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x4cd1ca); f_004c81c7(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4cd1de; continue; }
  pc = 0x4cd1d1; continue;
 }
 0x4cd1d1 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edi.wrapping_mul(1))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0x3du8); }
  if cpu.zf { pc = 0x4cd1f8; continue; }
  pc = 0x4cd1da; continue;
 }
 0x4cd1da => {
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x4cd1f8; continue; }
  pc = 0x4cd1de; continue;
 }
 0x4cd1de => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4cd1bf; continue; }
  pc = 0x4cd1e8; continue;
 }
 0x4cd1e8 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.r32(0x9b3b88u32)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 2u32); cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  pc = 0x4cd1f5; continue;
 }
 0x4cd1f5 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4cd1f8 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.r32(0x9b3b88u32)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 2u32); cpu.eax = v; }
  pc = 0x4cd1f5; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cd205(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cd205); }
 let mut pc: u32 = 0x4cd205;
 loop { match pc {
 0x4cd205 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x4cd214; continue; }
  pc = 0x4cd210; continue;
 }
 0x4cd210 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4cd214 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), 0x0u32); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.edi); cpu.eax = v; }
  if cpu.zf { pc = 0x4cd226; continue; }
  pc = 0x4cd21c; continue;
 }
 0x4cd21c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x4cd21c; continue; }
  pc = 0x4cd226; continue;
 }
 0x4cd226 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4cd236); f_004c3a16(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = cpu.esi; cpu.ebp = v; }
  if !cpu.zf { pc = 0x4cd247; continue; }
  pc = 0x4cd23f; continue;
 }
 0x4cd23f => {
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x4cd246); f_004c4d7b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4cd247; continue;
 }
 0x4cd247 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ebx = v; }
  pc = 0x4cd24b; continue;
 }
 0x4cd24b => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4cd262; continue; }
  pc = 0x4cd24f; continue;
 }
 0x4cd24f => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ebx.wrapping_add(0x4u32); cpu.ebx = v; }
  cpu.push(0x4cd258); f_004cf288(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  pc = 0x4cd24b; continue;
 }
 0x4cd262 => {
  { let v: u32 = cpu.and32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), 0x0u32); cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cd2ed(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cd2ed); }
 let mut pc: u32 = 0x4cd2ed;
 loop { match pc {
 0x4cd2ed => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x12u32; cpu.push(v); }
  { let v: u32 = cpu.edi | 0xffffffffu32; cpu.edi = v; }
  cpu.push(0x4cd2fd); f_004c5a9a(cpu);
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0xd3e7a0u32; cpu.ebp = v; }
  pc = 0x4cd30d; continue;
 }
 0x4cd30d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x4cd3b1; continue; }
  pc = 0x4cd318; continue;
 }
 0x4cd318 => {
  { let v: u32 = 0x480u32.wrapping_add(cpu.esi); cpu.eax = v; }
  pc = 0x4cd31e; continue;
 }
 0x4cd31e => {
  { cpu.sub32(cpu.esi, cpu.eax); }
  if !cpu.cf { pc = 0x4cd396; continue; }
  pc = 0x4cd322; continue;
 }
 0x4cd322 => {
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.esi)), 0x1u8); }
  if !cpu.zf { pc = 0x4cd36c; continue; }
  pc = 0x4cd328; continue;
 }
 0x4cd328 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esi)), 0x0u32); }
  if !cpu.zf { pc = 0x4cd351; continue; }
  pc = 0x4cd32e; continue;
 }
 0x4cd32e => {
  { let v = 0x11u32; cpu.push(v); }
  cpu.push(0x4cd335); f_004c5a9a(cpu);
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esi)), 0x0u32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4cd349; continue; }
  pc = 0x4cd33c; continue;
 }
 0x4cd33c => {
  { let v: u32 = 0xcu32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4d5144u32); cpu.push(0x4cd346); cpu.call(t);
  { let v: u32 = cpu.inc32(cpu.r32(0x8u32.wrapping_add(cpu.esi))); cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x4cd349; continue;
 }
 0x4cd349 => {
  { let v = 0x11u32; cpu.push(v); }
  cpu.push(0x4cd350); f_004c5afb(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4cd351; continue;
 }
 0x4cd351 => {
  { let v: u32 = 0xcu32.wrapping_add(cpu.esi); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x4d51bcu32); cpu.push(0x4cd35b); cpu.call(t);
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.esi)), 0x1u8); }
  if cpu.zf { pc = 0x4cd379; continue; }
  pc = 0x4cd361; continue;
 }
 0x4cd361 => {
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x4d5134u32); cpu.push(0x4cd368); cpu.call(t);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  pc = 0x4cd36c; continue;
 }
 0x4cd36c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x24u32); cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x480u32); cpu.eax = v; }
  pc = 0x4cd31e; continue;
 }
 0x4cd379 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) | 0xffffffffu32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.r32(0x0u32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { let v = 0x24u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.r32(0x14u32.wrapping_add(cpu.esp))); cpu.edi = v; }
  { cpu.sub32(cpu.edi, 0xffffffffu32); }
  if !cpu.zf { pc = 0x4cd3ff; continue; }
  pc = 0x4cd392; continue;
 }
 0x4cd392 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  pc = 0x4cd396; continue;
 }
 0x4cd396 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)).wrapping_add(0x20u32); cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebp.wrapping_add(0x4u32); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.ebp, 0xd3e8a0u32); }
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { pc = 0x4cd30d; continue; }
  pc = 0x4cd3af; continue;
 }
 0x4cd3af => {
  pc = 0x4cd3ff; continue;
 }
 0x4cd3b1 => {
  { let v: u32 = 0x480u32; cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4cd3bc); f_004c3a16(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x4cd3ff; continue; }
  pc = 0x4cd3c1; continue;
 }
 0x4cd3c1 => {
  { let v: u32 = cpu.r32(0xd3e8a0u32).wrapping_add(0x20u32); cpu.w32(0xd3e8a0u32, v); }
  { let v: u32 = 0xd3e7a0u32.wrapping_add(cpu.ebx.wrapping_mul(4)); cpu.ecx = v; }
  { let v: u32 = 0x480u32.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x4cd3d7; continue;
 }
 0x4cd3d7 => {
  { cpu.sub32(cpu.eax, cpu.edx); }
  if !cpu.cf { pc = 0x4cd3f3; continue; }
  pc = 0x4cd3db; continue;
 }
 0x4cd3db => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.eax)) & 0x0u8; cpu.w8(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) | 0xffffffffu32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)) & 0x0u32; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = 0xau8; cpu.w8(0x5u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x24u32); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.esi); cpu.edx = v; }
  pc = 0x4cd3d7; continue;
 }
 0x4cd3f3 => {
  { let v: u32 = cpu.shl32(cpu.ebx, 5u32); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4cd3fe); f_004cd54d(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4cd3ff; continue;
 }
 0x4cd3ff => {
  { let v = 0x12u32; cpu.push(v); }
  cpu.push(0x4cd406); f_004c5afb(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cd410(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cd410); }
 let mut pc: u32 = 0x4cd410;
 loop { match pc {
 0x4cd410 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.sub32(cpu.ecx, cpu.r32(0xd3e8a0u32)); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.cf { pc = 0x4cd473; continue; }
  pc = 0x4cd41e; continue;
 }
 0x4cd41e => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 5u32); cpu.eax = v; }
  { let v: u32 = 0xd3e7a0u32.wrapping_add(cpu.eax.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 2u32); cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))), 0xffffffffu32); }
  if !cpu.zf { pc = 0x4cd473; continue; }
  pc = 0x4cd43d; continue;
 }
 0x4cd43d => {
  { cpu.sub32(cpu.r32(0x4fe914u32), 0x1u32); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  if !cpu.zf { pc = 0x4cd469; continue; }
  pc = 0x4cd44b; continue;
 }
 0x4cd44b => {
  { let v: u32 = cpu.sub32(cpu.ecx, 0x0u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x4cd460; continue; }
  pc = 0x4cd450; continue;
 }
 0x4cd450 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if cpu.zf { pc = 0x4cd45b; continue; }
  pc = 0x4cd453; continue;
 }
 0x4cd453 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4cd469; continue; }
  pc = 0x4cd456; continue;
 }
 0x4cd456 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0xfffffff4u32; cpu.push(v); }
  pc = 0x4cd463; continue;
 }
 0x4cd45b => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0xfffffff5u32; cpu.push(v); }
  pc = 0x4cd463; continue;
 }
 0x4cd460 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0xfffffff6u32; cpu.push(v); }
  pc = 0x4cd463; continue;
 }
 0x4cd463 => {
  let t = cpu.r32(0x4d50e4u32); cpu.push(0x4cd469); cpu.call(t);
  pc = 0x4cd469; continue;
 }
 0x4cd469 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x4cd489; continue;
 }
 0x4cd473 => {
  cpu.push(0x4cd478); f_004c3da3(cpu);
  { let v: u32 = 0x9u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x4cd483); f_004c3dac(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) & 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x4cd489; continue;
 }
 0x4cd489 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cd48c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cd48c); }
 let mut pc: u32 = 0x4cd48c;
 loop { match pc {
 0x4cd48c => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.sub32(cpu.ecx, cpu.r32(0xd3e8a0u32)); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.cf { pc = 0x4cd4f2; continue; }
  pc = 0x4cd49a; continue;
 }
 0x4cd49a => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 5u32); cpu.eax = v; }
  { let v: u32 = 0xd3e7a0u32.wrapping_add(cpu.eax.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 2u32); cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.eax)), 0x1u8); }
  if cpu.zf { pc = 0x4cd4f2; continue; }
  pc = 0x4cd4bb; continue;
 }
 0x4cd4bb => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0xffffffffu32); }
  if cpu.zf { pc = 0x4cd4f2; continue; }
  pc = 0x4cd4c0; continue;
 }
 0x4cd4c0 => {
  { cpu.sub32(cpu.r32(0x4fe914u32), 0x1u32); }
  if !cpu.zf { pc = 0x4cd4e8; continue; }
  pc = 0x4cd4c9; continue;
 }
 0x4cd4c9 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.ecx, cpu.eax); cpu.ecx = v; }
  if cpu.zf { pc = 0x4cd4df; continue; }
  pc = 0x4cd4cf; continue;
 }
 0x4cd4cf => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if cpu.zf { pc = 0x4cd4da; continue; }
  pc = 0x4cd4d2; continue;
 }
 0x4cd4d2 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4cd4e8; continue; }
  pc = 0x4cd4d5; continue;
 }
 0x4cd4d5 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0xfffffff4u32; cpu.push(v); }
  pc = 0x4cd4e2; continue;
 }
 0x4cd4da => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0xfffffff5u32; cpu.push(v); }
  pc = 0x4cd4e2; continue;
 }
 0x4cd4df => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0xfffffff6u32; cpu.push(v); }
  pc = 0x4cd4e2; continue;
 }
 0x4cd4e2 => {
  let t = cpu.r32(0x4d50e4u32); cpu.push(0x4cd4e8); cpu.call(t);
  pc = 0x4cd4e8; continue;
 }
 0x4cd4e8 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))) | 0xffffffffu32; cpu.w32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4cd508; continue;
 }
 0x4cd4f2 => {
  cpu.push(0x4cd4f7); f_004c3da3(cpu);
  { let v: u32 = 0x9u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x4cd502); f_004c3dac(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) & 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x4cd508; continue;
 }
 0x4cd508 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cd50b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cd50b); }
 let mut pc: u32 = 0x4cd50b;
 loop { match pc {
 0x4cd50b => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0xd3e8a0u32)); }
  if !cpu.cf { pc = 0x4cd536; continue; }
  pc = 0x4cd517; continue;
 }
 0x4cd517 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xd3e7a0u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ecx = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4))), 0x1u8); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  if cpu.zf { pc = 0x4cd536; continue; }
  pc = 0x4cd533; continue;
 }
 0x4cd533 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4cd536 => {
  cpu.push(0x4cd53b); f_004c3da3(cpu);
  { let v: u32 = 0x9u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x4cd546); f_004c3dac(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) & 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cd54d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cd54d); }
 let mut pc: u32 = 0x4cd54d;
 loop { match pc {
 0x4cd54d => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xd3e7a0u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.esi = v; }
  { let v: u32 = 0xd3e7a0u32.wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.ebx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.edi = v; }
  { let v: u32 = cpu.shl32(cpu.edi, 2u32); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.edi); cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esi)), 0x0u32); }
  if !cpu.zf { pc = 0x4cd59b; continue; }
  pc = 0x4cd578; continue;
 }
 0x4cd578 => {
  { let v = 0x11u32; cpu.push(v); }
  cpu.push(0x4cd57f); f_004c5a9a(cpu);
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esi)), 0x0u32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4cd593; continue; }
  pc = 0x4cd586; continue;
 }
 0x4cd586 => {
  { let v: u32 = 0xcu32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4d5144u32); cpu.push(0x4cd590); cpu.call(t);
  { let v: u32 = cpu.inc32(cpu.r32(0x8u32.wrapping_add(cpu.esi))); cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x4cd593; continue;
 }
 0x4cd593 => {
  { let v = 0x11u32; cpu.push(v); }
  cpu.push(0x4cd59a); f_004c5afb(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4cd59b; continue;
 }
 0x4cd59b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.eax).wrapping_add(cpu.edi.wrapping_mul(1)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4d51bcu32); cpu.push(0x4cd5a8); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cd5ac(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cd5ac); }
 let mut pc: u32 = 0x4cd5ac;
 loop { match pc {
 0x4cd5ac => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xd3e7a0u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4d5134u32); cpu.push(0x4cd5cd); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cd5ce(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cd5ce); }
 let mut pc: u32 = 0x4cd5ce;
 loop { match pc {
 0x4cd5ce => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x1cu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.and8((cpu.ecx as u8), 0x80u8); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0xcu32; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x4cd5f4; continue; }
  pc = 0x4cd5eb; continue;
 }
 0x4cd5eb => {
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0x10u8; cpu.w8(0xffffffffu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4cd5ff; continue;
 }
 0x4cd5f4 => {
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0xffffffffu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x1u32; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4cd5ff; continue;
 }
 0x4cd5ff => {
  { let v: u32 = 0x8000u32; cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.ecx); }
  if !cpu.zf { pc = 0x4cd619; continue; }
  pc = 0x4cd608; continue;
 }
 0x4cd608 => {
  { cpu.and8(((cpu.ecx >> 8) as u8), 0x40u8); }
  if !cpu.zf { pc = 0x4cd615; continue; }
  pc = 0x4cd60d; continue;
 }
 0x4cd60d => {
  { cpu.sub32(cpu.r32(0x9b3ef4u32), cpu.eax); }
  if cpu.zf { pc = 0x4cd619; continue; }
  pc = 0x4cd615; continue;
 }
 0x4cd615 => {
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)) | 0x80u8; cpu.w8(0xffffffffu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4cd619; continue;
 }
 0x4cd619 => {
  { let v = 0x3u32; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.eax & cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.ebx); cpu.eax = v; }
  if cpu.zf { pc = 0x4cd640; continue; }
  pc = 0x4cd624; continue;
 }
 0x4cd624 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x4cd637; continue; }
  pc = 0x4cd627; continue;
 }
 0x4cd627 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x4cd6d2; continue; }
  pc = 0x4cd62e; continue;
 }
 0x4cd62e => {
  { let v: u32 = 0xc0000000u32; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4cd647; continue;
 }
 0x4cd637 => {
  { let v: u32 = 0x40000000u32; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4cd647; continue;
 }
 0x4cd640 => {
  { let v: u32 = 0x80000000u32; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4cd647; continue;
 }
 0x4cd647 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x10u32); }
  if cpu.zf { pc = 0x4cd675; continue; }
  pc = 0x4cd64f; continue;
 }
 0x4cd64f => {
  { cpu.sub32(cpu.eax, 0x20u32); }
  if cpu.zf { pc = 0x4cd66c; continue; }
  pc = 0x4cd654; continue;
 }
 0x4cd654 => {
  { cpu.sub32(cpu.eax, 0x30u32); }
  if cpu.zf { pc = 0x4cd663; continue; }
  pc = 0x4cd659; continue;
 }
 0x4cd659 => {
  { cpu.sub32(cpu.eax, 0x40u32); }
  if !cpu.zf { pc = 0x4cd6d2; continue; }
  pc = 0x4cd65e; continue;
 }
 0x4cd65e => {
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4cd678; continue;
 }
 0x4cd663 => {
  { let v: u32 = 0x2u32; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4cd678; continue;
 }
 0x4cd66c => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4cd678; continue;
 }
 0x4cd675 => {
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4cd678; continue;
 }
 0x4cd678 => {
  { let v: u32 = 0x700u32; cpu.edx = v; }
  { let v: u32 = 0x400u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx & cpu.edx; cpu.ecx = v; }
  { let v: u32 = 0x100u32; cpu.edi = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4cd6be; continue; }
  pc = 0x4cd68d; continue;
 }
 0x4cd68d => {
  if cpu.zf { pc = 0x4cd6b9; continue; }
  pc = 0x4cd68f; continue;
 }
 0x4cd68f => {
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x4cd6b9; continue; }
  pc = 0x4cd693; continue;
 }
 0x4cd693 => {
  { cpu.sub32(cpu.ecx, cpu.edi); }
  if cpu.zf { pc = 0x4cd6b0; continue; }
  pc = 0x4cd697; continue;
 }
 0x4cd697 => {
  { cpu.sub32(cpu.ecx, 0x200u32); }
  if cpu.zf { pc = 0x4cd6ec; continue; }
  pc = 0x4cd69f; continue;
 }
 0x4cd69f => {
  { cpu.sub32(cpu.ecx, 0x300u32); }
  if !cpu.zf { pc = 0x4cd6d2; continue; }
  pc = 0x4cd6a7; continue;
 }
 0x4cd6a7 => {
  { let v: u32 = 0x2u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4cd6fc; continue;
 }
 0x4cd6b0 => {
  { let v: u32 = 0x4u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4cd6fc; continue;
 }
 0x4cd6b9 => {
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4cd6fc; continue;
 }
 0x4cd6be => {
  { cpu.sub32(cpu.ecx, 0x500u32); }
  if cpu.zf { pc = 0x4cd6f5; continue; }
  pc = 0x4cd6c6; continue;
 }
 0x4cd6c6 => {
  { cpu.sub32(cpu.ecx, 0x600u32); }
  if cpu.zf { pc = 0x4cd6ec; continue; }
  pc = 0x4cd6ce; continue;
 }
 0x4cd6ce => {
  { cpu.sub32(cpu.ecx, cpu.edx); }
  if cpu.zf { pc = 0x4cd6f5; continue; }
  pc = 0x4cd6d2; continue;
 }
 0x4cd6d2 => {
  cpu.push(0x4cd6d7); f_004c3da3(cpu);
  { let v: u32 = 0x16u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x4cd6e2); f_004c3dac(cpu);
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x4cd898; continue;
 }
 0x4cd6ec => {
  { let v: u32 = 0x5u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4cd6fc; continue;
 }
 0x4cd6f5 => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4cd6fc; continue;
 }
 0x4cd6fc => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x80u32; cpu.esi = v; }
  { cpu.and32(cpu.edi, cpu.eax); }
  if cpu.zf { pc = 0x4cd71b; continue; }
  pc = 0x4cd708; continue;
 }
 0x4cd708 => {
  { let v: u32 = cpu.r32(0x9b3b68u32); cpu.ecx = v; }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.and8((cpu.ecx as u8), 0x80u8); }
  if !cpu.zf { pc = 0x4cd71b; continue; }
  pc = 0x4cd718; continue;
 }
 0x4cd718 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x4cd71b; continue;
 }
 0x4cd71b => {
  { cpu.and8((cpu.eax as u8), 0x40u8); }
  if cpu.zf { pc = 0x4cd729; continue; }
  pc = 0x4cd71f; continue;
 }
 0x4cd71f => {
  { let v: u32 = cpu.esi | 0x4000000u32; cpu.esi = v; }
  { let v: u8 = cpu.r8(0xfffffff6u32.wrapping_add(cpu.ebp)) | 0x1u8; cpu.w8(0xfffffff6u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4cd729; continue;
 }
 0x4cd729 => {
  { cpu.and8(((cpu.eax >> 8) as u8), 0x10u8); }
  if cpu.zf { pc = 0x4cd730; continue; }
  pc = 0x4cd72e; continue;
 }
 0x4cd72e => {
  { let v: u32 = cpu.esi | cpu.edi; cpu.esi = v; }
  pc = 0x4cd730; continue;
 }
 0x4cd730 => {
  { cpu.and8((cpu.eax as u8), 0x20u8); }
  if cpu.zf { pc = 0x4cd73c; continue; }
  pc = 0x4cd734; continue;
 }
 0x4cd734 => {
  { let v: u32 = cpu.esi | 0x8000000u32; cpu.esi = v; }
  pc = 0x4cd746; continue;
 }
 0x4cd73c => {
  { cpu.and8((cpu.eax as u8), 0x10u8); }
  if cpu.zf { pc = 0x4cd746; continue; }
  pc = 0x4cd740; continue;
 }
 0x4cd740 => {
  { let v: u32 = cpu.esi | 0x10000000u32; cpu.esi = v; }
  pc = 0x4cd746; continue;
 }
 0x4cd746 => {
  cpu.push(0x4cd74b); f_004cd2ed(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.edi | 0xffffffffu32; cpu.edi = v; }
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if !cpu.zf { pc = 0x4cd76e; continue; }
  pc = 0x4cd754; continue;
 }
 0x4cd754 => {
  cpu.push(0x4cd759); f_004c3da3(cpu);
  { let v: u32 = 0x18u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x4cd764); f_004c3dac(cpu);
  { let v: u32 = cpu.and32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x0u32); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x4cd898; continue;
 }
 0x4cd76e => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4d50e8u32); cpu.push(0x4cd787); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if !cpu.zf { pc = 0x4cd7a1; continue; }
  pc = 0x4cd78d; continue;
 }
 0x4cd78d => {
  let t = cpu.r32(0x4d50acu32); cpu.push(0x4cd793); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4cd799); f_004c3d30(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  pc = 0x4cd88f; continue;
 }
 0x4cd7a1 => {
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x4d5108u32); cpu.push(0x4cd7a8); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4cd7b5; continue; }
  pc = 0x4cd7ac; continue;
 }
 0x4cd7ac => {
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x4d5124u32); cpu.push(0x4cd7b3); cpu.call(t);
  pc = 0x4cd78d; continue;
 }
 0x4cd7b5 => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x4cd7c0; continue; }
  pc = 0x4cd7ba; continue;
 }
 0x4cd7ba => {
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)) | 0x40u8; cpu.w8(0xffffffffu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4cd7c9; continue;
 }
 0x4cd7c0 => {
  { cpu.sub32(cpu.eax, 0x3u32); }
  if !cpu.zf { pc = 0x4cd7c9; continue; }
  pc = 0x4cd7c5; continue;
 }
 0x4cd7c5 => {
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)) | 0x8u8; cpu.w8(0xffffffffu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4cd7c9; continue;
 }
 0x4cd7c9 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4cd7d0); f_004cd410(cpu);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 5u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = 0xd3e7a0u32.wrapping_add(cpu.eax.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8) | 0x1u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xbu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 2u32); cpu.esi = v; }
  { let v: u8 = cpu.and8(cpu.r8(0xbu32.wrapping_add(cpu.ebp)), 0x48u8); cpu.w8(0xbu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  if !cpu.zf { pc = 0x4cd876; continue; }
  pc = 0x4cd7fe; continue;
 }
 0x4cd7fe => {
  { cpu.and8((cpu.ecx as u8), 0x80u8); }
  if cpu.zf { pc = 0x4cd876; continue; }
  pc = 0x4cd803; continue;
 }
 0x4cd803 => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.ebp)), 0x2u8); }
  if cpu.zf { pc = 0x4cd876; continue; }
  pc = 0x4cd809; continue;
 }
 0x4cd809 => {
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4cd813); f_004c9026(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x4cd837; continue; }
  pc = 0x4cd81e; continue;
 }
 0x4cd81e => {
  cpu.push(0x4cd823); f_004c3dac(cpu);
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x83u32); }
  if cpu.zf { pc = 0x4cd876; continue; }
  pc = 0x4cd82b; continue;
 }
 0x4cd82b => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4cd831); f_004c848b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.or32(cpu.esi, 0xffffffffu32); cpu.esi = v; }
  pc = 0x4cd88f; continue;
 }
 0x4cd837 => {
  { let v: u8 = cpu.r8(0x13u32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0x13u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x13u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4cd847); f_004ca436(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4cd864; continue; }
  pc = 0x4cd84e; continue;
 }
 0x4cd84e => {
  { cpu.sub8(cpu.r8(0x13u32.wrapping_add(cpu.ebp)), 0x1au8); }
  if !cpu.zf { pc = 0x4cd864; continue; }
  pc = 0x4cd854; continue;
 }
 0x4cd854 => {
  { let v = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4cd85d); f_004cf2b3(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x4cd82b; continue; }
  pc = 0x4cd864; continue;
 }
 0x4cd864 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4cd86e); f_004c9026(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x4cd82b; continue; }
  pc = 0x4cd876; continue;
 }
 0x4cd876 => {
  { cpu.sub8(cpu.r8(0xbu32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x4cd88d; continue; }
  pc = 0x4cd87c; continue;
 }
 0x4cd87c => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.ebp)), 0x8u8); }
  if cpu.zf { pc = 0x4cd88d; continue; }
  pc = 0x4cd882; continue;
 }
 0x4cd882 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u8 = cpu.or8(cpu.r8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))), 0x20u8); cpu.w8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  pc = 0x4cd88d; continue;
 }
 0x4cd88d => {
  { let v: u32 = cpu.ebx; cpu.esi = v; }
  pc = 0x4cd88f; continue;
 }
 0x4cd88f => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4cd895); f_004cd5ac(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x4cd898; continue;
 }
 0x4cd898 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cd89d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cd89d); }
 let mut pc: u32 = 0x4cd89d;
 loop { match pc {
 0x4cd89d => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x58u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r16(0x0u32.wrapping_add(cpu.eax)) as u32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x4cd8e2; continue; }
  pc = 0x4cd8b7; continue;
 }
 0x4cd8b7 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x4cd8de; continue; }
  pc = 0x4cd8ba; continue;
 }
 0x4cd8ba => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x4cd8da; continue; }
  pc = 0x4cd8bd; continue;
 }
 0x4cd8bd => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x4cd8d6; continue; }
  pc = 0x4cd8c0; continue;
 }
 0x4cd8c0 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x4cd8e2; continue; }
  pc = 0x4cd8c3; continue;
 }
 0x4cd8c3 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x4cd8ce; continue; }
  pc = 0x4cd8c7; continue;
 }
 0x4cd8c7 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x4cd938; continue; }
  pc = 0x4cd8ca; continue;
 }
 0x4cd8ca => {
  { let v = 0x10u32; cpu.push(v); }
  pc = 0x4cd8e4; continue;
 }
 0x4cd8ce => {
  { let v: u32 = 0x1u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x4cd938; continue;
 }
 0x4cd8d6 => {
  { let v = 0x12u32; cpu.push(v); }
  pc = 0x4cd8e4; continue;
 }
 0x4cd8da => {
  { let v = 0x11u32; cpu.push(v); }
  pc = 0x4cd8e4; continue;
 }
 0x4cd8de => {
  { let v = 0x4u32; cpu.push(v); }
  pc = 0x4cd8e4; continue;
 }
 0x4cd8e2 => {
  { let v = 0x8u32; cpu.push(v); }
  pc = 0x4cd8e4; continue;
 }
 0x4cd8e4 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4cd8f0); f_004c6e3b(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4cd938; continue; }
  pc = 0x4cd8f7; continue;
 }
 0x4cd8f7 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x10u32); }
  if cpu.zf { pc = 0x4cd90f; continue; }
  pc = 0x4cd8ff; continue;
 }
 0x4cd8ff => {
  { cpu.sub32(cpu.eax, 0x16u32); }
  if cpu.zf { pc = 0x4cd90f; continue; }
  pc = 0x4cd904; continue;
 }
 0x4cd904 => {
  { cpu.sub32(cpu.eax, 0x1du32); }
  if cpu.zf { pc = 0x4cd90f; continue; }
  pc = 0x4cd909; continue;
 }
 0x4cd909 => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)) & 0xfffffffeu32; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4cd921; continue;
 }
 0x4cd90f => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.rf64(0x10u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v: u32 = cpu.ecx & 0xffffffe3u32; cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf64(0xffffffd0u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = cpu.ecx | 0x3u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4cd921; continue;
 }
 0x4cd921 => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffa8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4cd935); f_004c6b88(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  pc = 0x4cd938; continue;
 }
 0x4cd938 => {
  { let v = 0xffffu32; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4cd945); f_004c72c7(cpu);
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), 0x8u32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x4cd960; continue; }
  pc = 0x4cd94c; continue;
 }
 0x4cd94c => {
  { cpu.sub32(cpu.r32(0x4ff480u32), 0x0u32); }
  if !cpu.zf { pc = 0x4cd960; continue; }
  pc = 0x4cd955; continue;
 }
 0x4cd955 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4cd95b); f_004cc135(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4cd968; continue; }
  pc = 0x4cd960; continue;
 }
 0x4cd960 => {
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x4cd967); f_004c70da(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4cd968; continue;
 }
 0x4cd968 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004ce6fb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4ce6fb); }
 let mut pc: u32 = 0x4ce6fb;
 loop { match pc {
 0x4ce6fb => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0xeu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x7ff0u32; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx & cpu.ecx; cpu.edx = v; }
  { cpu.sub16((cpu.edx as u16), (cpu.ecx as u16)); }
  if !cpu.zf { pc = 0x4ce73b; continue; }
  pc = 0x4ce70f; continue;
 }
 0x4ce70f => {
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x4ce71c); f_004c718f(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x4ce734; continue; }
  pc = 0x4ce721; continue;
 }
 0x4ce721 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x4ce730; continue; }
  pc = 0x4ce724; continue;
 }
 0x4ce724 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x4ce72c; continue; }
  pc = 0x4ce727; continue;
 }
 0x4ce727 => {
  { let v = 0x1u32; cpu.push(v); }
  pc = 0x4ce729; continue;
 }
 0x4ce729 => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4ce72c => {
  { let v = 0x2u32; cpu.push(v); }
  pc = 0x4ce729; continue;
 }
 0x4ce730 => {
  { let v = 0x4u32; cpu.push(v); }
  pc = 0x4ce729; continue;
 }
 0x4ce734 => {
  { let v: u32 = 0x200u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4ce73b => {
  { let v: u32 = cpu.eax & 0x8000u32; cpu.eax = v; }
  { cpu.and16((cpu.edx as u16), (cpu.edx as u16)); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  if !cpu.zf { pc = 0x4ce765; continue; }
  pc = 0x4ce747; continue;
 }
 0x4ce747 => {
  { cpu.and32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0xfffffu32); }
  if !cpu.zf { pc = 0x4ce756; continue; }
  pc = 0x4ce750; continue;
 }
 0x4ce750 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x4ce765; continue; }
  pc = 0x4ce756; continue;
 }
 0x4ce756 => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) & 0x90u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.add32(cpu.eax, 0x80u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4ce765 => {
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x4d5738u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  if !cpu.zf { pc = 0x4ce780; continue; }
  pc = 0x4ce775; continue;
 }
 0x4ce775 => {
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) & 0xe0u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.add32(cpu.eax, 0x40u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4ce780 => {
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) & 0x8u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.add32(cpu.eax, 0x100u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004ce78d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4ce78d); }
 let mut pc: u32 = 0x4ce78d;
 loop { match pc {
 0x4ce78d => {
  { let v = 0x4u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x4ce79a); f_004ce79e(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004ce79e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4ce79e); }
 let mut pc: u32 = 0x4ce79e;
 loop { match pc {
 0x4ce79e => {
  { let v: u32 = cpu.r8(0x4u32.wrapping_add(cpu.esp)) as u32; cpu.eax = v; }
  { let v: u8 = cpu.r8(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8(cpu.r8(0xd3e661u32.wrapping_add(cpu.eax)), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x4ce7cb; continue; }
  pc = 0x4ce7af; continue;
 }
 0x4ce7af => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esp)), 0x0u32); }
  if cpu.zf { pc = 0x4ce7c4; continue; }
  pc = 0x4ce7b6; continue;
 }
 0x4ce7b6 => {
  { let v: u32 = cpu.r16(0x4feb4au32.wrapping_add(cpu.eax.wrapping_mul(2))) as u32; cpu.eax = v; }
  { let v: u32 = cpu.eax & cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  pc = 0x4ce7c6; continue;
 }
 0x4ce7c4 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x4ce7c6; continue;
 }
 0x4ce7c6 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4ce7cb; continue; }
  pc = 0x4ce7ca; continue;
 }
 0x4ce7ca => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4ce7cb => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004ce7cf(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4ce7cf); }
 let mut pc: u32 = 0x4ce7cf;
 loop { match pc {
 0x4ce7cf => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x9b3ed8u32), cpu.ebx); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.zf { pc = 0x4ce81e; continue; }
  pc = 0x4ce7dc; continue;
 }
 0x4ce7dc => {
  { let v = 0x4d7238u32; cpu.push(v); }
  let t = cpu.r32(0x4d5088u32); cpu.push(0x4ce7e7); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x4ce854; continue; }
  pc = 0x4ce7ed; continue;
 }
 0x4ce7ed => {
  { let v: u32 = cpu.r32(0x4d5084u32); cpu.esi = v; }
  { let v = 0x4d722cu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x4ce7fb); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0x9b3ed8u32, v); }
  if cpu.zf { pc = 0x4ce854; continue; }
  pc = 0x4ce804; continue;
 }
 0x4ce804 => {
  { let v = 0x4d721cu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x4ce80c); cpu.call(t);
  { let v = 0x4d7208u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x9b3edcu32, v); }
  let t = cpu.esi; cpu.push(0x4ce819); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x9b3ee0u32, v); }
  pc = 0x4ce81e; continue;
 }
 0x4ce81e => {
  { let v: u32 = cpu.r32(0x9b3edcu32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4ce83d; continue; }
  pc = 0x4ce827; continue;
 }
 0x4ce827 => {
  let t = cpu.eax; cpu.push(0x4ce829); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x4ce83d; continue; }
  pc = 0x4ce82f; continue;
 }
 0x4ce82f => {
  { let v: u32 = cpu.r32(0x9b3ee0u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4ce83d; continue; }
  pc = 0x4ce838; continue;
 }
 0x4ce838 => {
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.eax; cpu.push(0x4ce83b); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x4ce83d; continue;
 }
 0x4ce83d => {
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x9b3ed8u32); cpu.push(0x4ce850); cpu.call(t);
  pc = 0x4ce850; continue;
 }
 0x4ce850 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4ce854 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4ce850; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004ce858(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4ce858); }
 let mut pc: u32 = 0x4ce858;
 loop { match pc {
 0x4ce858 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.edx); }
  if cpu.cf { pc = 0x4ce86e; continue; }
  pc = 0x4ce86a; continue;
 }
 0x4ce86a => {
  { cpu.sub32(cpu.ecx, cpu.esi); }
  if !cpu.cf { pc = 0x4ce871; continue; }
  pc = 0x4ce86e; continue;
 }
 0x4ce86e => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x4ce871; continue;
 }
 0x4ce871 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004ce879(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4ce879); }
 let mut pc: u32 = 0x4ce879;
 loop { match pc {
 0x4ce879 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x4ce88d); f_004ce858(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4ce8ab; continue; }
  pc = 0x4ce894; continue;
 }
 0x4ce894 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(v); }
  cpu.push(0x4ce8a1); f_004ce858(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4ce8ab; continue; }
  pc = 0x4ce8a8; continue;
 }
 0x4ce8a8 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x8u32.wrapping_add(cpu.esi))); cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x4ce8ab; continue;
 }
 0x4ce8ab => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(v); }
  cpu.push(0x4ce8b9); f_004ce858(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4ce8c3; continue; }
  pc = 0x4ce8c0; continue;
 }
 0x4ce8c0 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x8u32.wrapping_add(cpu.esi))); cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x4ce8c3; continue;
 }
 0x4ce8c3 => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(v); }
  cpu.push(0x4ce8d1); f_004ce858(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004ce8d7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4ce8d7); }
 let mut pc: u32 = 0x4ce8d7;
 loop { match pc {
 0x4ce8d7 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(1)); cpu.esi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 31u32); cpu.ecx = v; }
  { let v: u32 = cpu.esi | cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.shr32(cpu.edx, 31u32); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 1u32); cpu.ecx = v; }
  { let v: u32 = cpu.or32(cpu.ecx, cpu.edx); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004ce905(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4ce905); }
 let mut pc: u32 = 0x4ce905;
 loop { match pc {
 0x4ce905 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 31u32); cpu.esi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 1u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx | cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.edi, 31u32); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 1u32); cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.edx, 1u32); cpu.edx = v; }
  { let v: u32 = cpu.or32(cpu.ecx, cpu.edi); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004ce932(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4ce932); }
 let mut pc: u32 = 0x4ce932;
 loop { match pc {
 0x4ce932 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x404eu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  if (cpu.cf || cpu.zf) { pc = 0x4ce9a6; continue; }
  pc = 0x4ce955; continue;
 }
 0x4ce955 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4ce959; continue;
 }
 0x4ce959 => {
  { let v: u32 = cpu.ebx; cpu.esi = v; }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { cpu.movs(4, false); }
  { cpu.movs(4, false); }
  { let v = cpu.ebx; cpu.push(v); }
  { cpu.movs(4, false); }
  cpu.push(0x4ce967); f_004ce8d7(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4ce96d); f_004ce8d7(cpu);
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4ce977); f_004ce879(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4ce97d); f_004ce8d7(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4ce998); f_004ce879(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x8u32.wrapping_add(cpu.ebp))); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.dec32(cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x4ce959; continue; }
  pc = 0x4ce9a3; continue;
 }
 0x4ce9a3 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x4ce9a6; continue;
 }
 0x4ce9a6 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebx)), cpu.edx); }
  if !cpu.zf { pc = 0x4ce9d3; continue; }
  pc = 0x4ce9ab; continue;
 }
 0x4ce9ab => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.shr32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.shr32(cpu.esi, 16u32); cpu.esi = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 16u32); cpu.ecx = v; }
  { let v: u32 = cpu.esi | cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)).wrapping_add(0xfff0u32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x4ce9a6; continue;
 }
 0x4ce9d3 => {
  { let v: u32 = 0x8000u32; cpu.esi = v; }
  pc = 0x4ce9d8; continue;
 }
 0x4ce9d8 => {
  { cpu.and32(cpu.r32(0x8u32.wrapping_add(cpu.ebx)), cpu.esi); }
  if !cpu.zf { pc = 0x4ce9ed; continue; }
  pc = 0x4ce9dd; continue;
 }
 0x4ce9dd => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4ce9e3); f_004ce8d7(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)).wrapping_add(0xffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4ce9d8; continue;
 }
 0x4ce9ed => {
  { let v: u16 = cpu.r16(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0xau32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004ce9f9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4ce9f9); }
 let mut pc: u32 = 0x4ce9f9;
 loop { match pc {
 0x4ce9f9 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x1cu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = 0x7fffu32; cpu.esi = v; }
  { let v: u32 = cpu.ecx & 0x8000u32; cpu.ecx = v; }
  { let v: u32 = cpu.eax & cpu.esi; cpu.eax = v; }
  { cpu.and16((cpu.ecx as u16), (cpu.ecx as u16)); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u8 = 0xccu8; cpu.w8(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0xccu8; cpu.w8(0xffffffe5u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0xccu8; cpu.w8(0xffffffe6u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0xccu8; cpu.w8(0xffffffe7u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0xccu8; cpu.w8(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0xccu8; cpu.w8(0xffffffe9u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0xccu8; cpu.w8(0xffffffeau32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0xccu8; cpu.w8(0xffffffebu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0xccu8; cpu.w8(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0xccu8; cpu.w8(0xffffffedu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0xfbu8; cpu.w8(0xffffffeeu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0x3fu8; cpu.w8(0xffffffefu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  if cpu.zf { pc = 0x4cea5b; continue; }
  pc = 0x4cea55; continue;
 }
 0x4cea55 => {
  { let v: u8 = 0x2du8; cpu.w8(0x2u32.wrapping_add(cpu.ebx), v); }
  pc = 0x4cea5f; continue;
 }
 0x4cea5b => {
  { let v: u8 = 0x20u8; cpu.w8(0x2u32.wrapping_add(cpu.ebx), v); }
  pc = 0x4cea5f; continue;
 }
 0x4cea5f => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { cpu.and16((cpu.edx as u16), (cpu.edx as u16)); }
  if !cpu.zf { pc = 0x4cea85; continue; }
  pc = 0x4cea67; continue;
 }
 0x4cea67 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x4cea85; continue; }
  pc = 0x4cea6b; continue;
 }
 0x4cea6b => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), cpu.edi); }
  if !cpu.zf { pc = 0x4cea85; continue; }
  pc = 0x4cea70; continue;
 }
 0x4cea70 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.ebx)) & 0x0u16; cpu.w16(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = 0x20u8; cpu.w8(0x2u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = 0x1u8; cpu.w8(0x3u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = 0x30u8; cpu.w8(0x4u32.wrapping_add(cpu.ebx), v); }
  pc = 0x4cec83; continue;
 }
 0x4cea85 => {
  { cpu.sub16((cpu.edx as u16), (cpu.esi as u16)); }
  if !cpu.zf { pc = 0x4ceb04; continue; }
  pc = 0x4cea8a; continue;
 }
 0x4cea8a => {
  { let v: u32 = 0x80000000u32; cpu.eax = v; }
  { let v: u16 = 0x1u16; cpu.w16(0x0u32.wrapping_add(cpu.ebx), v); }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if !cpu.zf { pc = 0x4cea9e; continue; }
  pc = 0x4cea98; continue;
 }
 0x4cea98 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x4ceaad; continue; }
  pc = 0x4cea9e; continue;
 }
 0x4cea9e => {
  { cpu.and32(cpu.edi, 0x40000000u32); }
  if !cpu.zf { pc = 0x4ceaad; continue; }
  pc = 0x4ceaa6; continue;
 }
 0x4ceaa6 => {
  { let v = 0x4d725cu32; cpu.push(v); }
  pc = 0x4ceaf3; continue;
 }
 0x4ceaad => {
  { cpu.and16((cpu.ecx as u16), (cpu.ecx as u16)); }
  if cpu.zf { pc = 0x4ceac7; continue; }
  pc = 0x4ceab2; continue;
 }
 0x4ceab2 => {
  { cpu.sub32(cpu.edi, 0xc0000000u32); }
  if !cpu.zf { pc = 0x4ceac7; continue; }
  pc = 0x4ceaba; continue;
 }
 0x4ceaba => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x4ceaee; continue; }
  pc = 0x4ceac0; continue;
 }
 0x4ceac0 => {
  { let v = 0x4d7254u32; cpu.push(v); }
  pc = 0x4cead6; continue;
 }
 0x4ceac7 => {
  { cpu.sub32(cpu.edi, cpu.eax); }
  if !cpu.zf { pc = 0x4ceaee; continue; }
  pc = 0x4ceacb; continue;
 }
 0x4ceacb => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x4ceaee; continue; }
  pc = 0x4cead1; continue;
 }
 0x4cead1 => {
  { let v = 0x4d724cu32; cpu.push(v); }
  pc = 0x4cead6; continue;
 }
 0x4cead6 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4ceadf); f_004ca6c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u8 = 0x5u8; cpu.w8(0x3u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4ceae5; continue;
 }
 0x4ceae5 => {
  { let v: u32 = cpu.and32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4cec5c; continue;
 }
 0x4ceaee => {
  { let v = 0x4d7244u32; cpu.push(v); }
  pc = 0x4ceaf3; continue;
 }
 0x4ceaf3 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4ceafc); f_004ca6c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u8 = 0x6u8; cpu.w8(0x3u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4ceae5; continue;
 }
 0x4ceb04 => {
  { let v: u32 = (cpu.edx as u16) as u32; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 24u32); cpu.ecx = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, 0x4d10u32); cpu.eax = v; }
  { let v: u32 = cpu.shr32(cpu.esi, 8u32); cpu.esi = v; }
  { let v: u16 = cpu.r16(0xfffffff0u32.wrapping_add(cpu.ebp)) & 0x0u16; cpu.w16(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0xfffffffau32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.imul2_32(cpu.ecx, 0x4du32); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xfffffff6u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xecbced0cu32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.esi, 16u32); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff2u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = (cpu.esi as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4ceb4a); f_004ceeac(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub16(cpu.r16(0xfffffffau32.wrapping_add(cpu.ebp)), 0x3fffu16); }
  if cpu.cf { pc = 0x4ceb65; continue; }
  pc = 0x4ceb55; continue;
 }
 0x4ceb55 => {
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4ceb63); f_004cec8c(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4ceb65; continue;
 }
 0x4ceb65 => {
  { cpu.and8(cpu.r8(0x18u32.wrapping_add(cpu.ebp)), 0x1u8); }
  { let v: u16 = (cpu.esi as u16); cpu.w16(0x0u32.wrapping_add(cpu.ebx), v); }
  if cpu.zf { pc = 0x4ceb7f; continue; }
  pc = 0x4ceb6e; continue;
 }
 0x4ceb6e => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = (cpu.esi as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.eax); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4ceb82; continue; }
  pc = 0x4ceb7a; continue;
 }
 0x4ceb7a => {
  pc = 0x4cea70; continue;
 }
 0x4ceb7f => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  pc = 0x4ceb82; continue;
 }
 0x4ceb82 => {
  { cpu.sub32(cpu.edi, 0x15u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4ceb8a; continue; }
  pc = 0x4ceb87; continue;
 }
 0x4ceb87 => {
  { let v = 0x15u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x4ceb8a; continue;
 }
 0x4ceb8a => {
  { let v: u32 = cpu.r16(0xfffffffau32.wrapping_add(cpu.ebp)) as u32; cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_sub(0x3ffeu32); cpu.esi = v; }
  { let v: u16 = cpu.r16(0xfffffffau32.wrapping_add(cpu.ebp)) & 0x0u16; cpu.w16(0xfffffffau32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x8u32; cpu.w32(0x1cu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4ceba0; continue;
 }
 0x4ceba0 => {
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4ceba9); f_004ce8d7(cpu);
  { let v: u32 = cpu.dec32(cpu.r32(0x1cu32.wrapping_add(cpu.ebp))); cpu.w32(0x1cu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4ceba0; continue; }
  pc = 0x4cebaf; continue;
 }
 0x4cebaf => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.sf == cpu.of) { pc = 0x4cebca; continue; }
  pc = 0x4cebb3; continue;
 }
 0x4cebb3 => {
  { let v: u32 = cpu.neg32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.and32(cpu.esi, 0xffu32); cpu.esi = v; }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4cebca; continue; }
  pc = 0x4cebbd; continue;
 }
 0x4cebbd => {
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4cebc6); f_004ce905(cpu);
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4cebbd; continue; }
  pc = 0x4cebca; continue;
 }
 0x4cebca => {
  { let v: u32 = 0x1u32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.ebp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4cec27; continue; }
  pc = 0x4cebd7; continue;
 }
 0x4cebd7 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4cebda; continue;
 }
 0x4cebda => {
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.esi = v; }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { cpu.movs(4, false); }
  { cpu.movs(4, false); }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { cpu.movs(4, false); }
  cpu.push(0x4cebec); f_004ce8d7(cpu);
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4cebf5); f_004ce8d7(cpu);
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4cec02); f_004ce879(cpu);
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4cec0b); f_004ce8d7(cpu);
  { let v: u8 = cpu.r8(0xfffffffbu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0xfffffffbu32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0xfffffffbu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x30u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.r32(0x1cu32.wrapping_add(cpu.ebp))); cpu.w32(0x1cu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.dec32(cpu.r32(0x14u32.wrapping_add(cpu.ebp))); cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  if !cpu.zf { pc = 0x4cebda; continue; }
  pc = 0x4cec24; continue;
 }
 0x4cec24 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x4cec27; continue;
 }
 0x4cec27 => {
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { cpu.sub8((cpu.ecx as u8), 0x35u8); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebx); cpu.ecx = v; }
  if (cpu.sf != cpu.of) { pc = 0x4cec64; continue; }
  pc = 0x4cec34; continue;
 }
 0x4cec34 => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.cf { pc = 0x4cec47; continue; }
  pc = 0x4cec38; continue;
 }
 0x4cec38 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x39u8); }
  if !cpu.zf { pc = 0x4cec43; continue; }
  pc = 0x4cec3d; continue;
 }
 0x4cec3d => {
  { let v: u8 = 0x30u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  pc = 0x4cec34; continue;
 }
 0x4cec43 => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.cf { pc = 0x4cec4b; continue; }
  pc = 0x4cec47; continue;
 }
 0x4cec47 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u16 = cpu.inc16(cpu.r16(0x0u32.wrapping_add(cpu.ebx))); cpu.w16(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x4cec4b; continue;
 }
 0x4cec4b => {
  { let v: u8 = cpu.inc8(cpu.r8(0x0u32.wrapping_add(cpu.eax))); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4cec4d; continue;
 }
 0x4cec4d => {
  { let v: u8 = (cpu.eax as u8).wrapping_sub((cpu.ebx as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_sub(0x3u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = (cpu.eax as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u8 = cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(1))), 0x0u8); cpu.w8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(1)), v); }
  pc = 0x4cec5c; continue;
 }
 0x4cec5c => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x4cec5f; continue;
 }
 0x4cec5f => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4cec64 => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.cf { pc = 0x4cec74; continue; }
  pc = 0x4cec68; continue;
 }
 0x4cec68 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x30u8); }
  if !cpu.zf { pc = 0x4cec70; continue; }
  pc = 0x4cec6d; continue;
 }
 0x4cec6d => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  pc = 0x4cec64; continue;
 }
 0x4cec70 => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.cf { pc = 0x4cec4d; continue; }
  pc = 0x4cec74; continue;
 }
 0x4cec74 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.ebx)) & 0x0u16; cpu.w16(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = 0x20u8; cpu.w8(0x2u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = 0x1u8; cpu.w8(0x3u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = 0x30u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x4cec83; continue;
 }
 0x4cec83 => {
  { let v: u8 = cpu.and8(cpu.r8(0x5u32.wrapping_add(cpu.ebx)), 0x0u8); cpu.w8(0x5u32.wrapping_add(cpu.ebx), v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x4cec5f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cec8c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cec8c); }
 let mut pc: u32 = 0x4cec8c;
 loop { match pc {
 0x4cec8c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x24u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u16 = cpu.r16(0xau32.wrapping_add(cpu.ebx)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = cpu.r16(0xau32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = 0x7fffu32; cpu.edx = v; }
  { let v: u32 = cpu.edi ^ cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.eax & cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.ecx & cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.edi & 0x8000u32; cpu.edi = v; }
  { cpu.sub16((cpu.eax as u16), 0x7fffu16); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  if !cpu.cf { pc = 0x4cee8c; continue; }
  pc = 0x4cecd4; continue;
 }
 0x4cecd4 => {
  { cpu.sub16((cpu.ecx as u16), 0x7fffu16); }
  if !cpu.cf { pc = 0x4cee8c; continue; }
  pc = 0x4cecdf; continue;
 }
 0x4cecdf => {
  { cpu.sub16((cpu.edx as u16), 0xbffdu16); }
  if (!cpu.cf && !cpu.zf) { pc = 0x4cee8c; continue; }
  pc = 0x4cecea; continue;
 }
 0x4cecea => {
  { cpu.sub16((cpu.edx as u16), 0x3fbfu16); }
  if (!cpu.cf && !cpu.zf) { pc = 0x4cecf5; continue; }
  pc = 0x4cecf1; continue;
 }
 0x4cecf1 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4ced2f; continue;
 }
 0x4cecf5 => {
  { cpu.and16((cpu.eax as u16), (cpu.eax as u16)); }
  { let v: u32 = 0x7fffffffu32; cpu.edx = v; }
  if !cpu.zf { pc = 0x4ced17; continue; }
  pc = 0x4cecff; continue;
 }
 0x4cecff => {
  { let v: u32 = cpu.inc32(cpu.r32(0x8u32.wrapping_add(cpu.ebp))); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.r32(0x8u32.wrapping_add(cpu.esi)), cpu.edx); }
  if !cpu.zf { pc = 0x4ced17; continue; }
  pc = 0x4ced07; continue;
 }
 0x4ced07 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.esi)), cpu.eax); }
  if !cpu.zf { pc = 0x4ced19; continue; }
  pc = 0x4ced0e; continue;
 }
 0x4ced0e => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), cpu.eax); }
  if !cpu.zf { pc = 0x4ced19; continue; }
  pc = 0x4ced12; continue;
 }
 0x4ced12 => {
  pc = 0x4cee86; continue;
 }
 0x4ced17 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x4ced19; continue;
 }
 0x4ced19 => {
  { cpu.sub16((cpu.ecx as u16), (cpu.eax as u16)); }
  if !cpu.zf { pc = 0x4ced3c; continue; }
  pc = 0x4ced1e; continue;
 }
 0x4ced1e => {
  { let v: u32 = cpu.inc32(cpu.r32(0x8u32.wrapping_add(cpu.ebp))); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.r32(0x8u32.wrapping_add(cpu.ebx)), cpu.edx); }
  if !cpu.zf { pc = 0x4ced3c; continue; }
  pc = 0x4ced26; continue;
 }
 0x4ced26 => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.ebx)), cpu.eax); }
  if !cpu.zf { pc = 0x4ced3c; continue; }
  pc = 0x4ced2b; continue;
 }
 0x4ced2b => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ebx)), cpu.eax); }
  if !cpu.zf { pc = 0x4ced3c; continue; }
  pc = 0x4ced2f; continue;
 }
 0x4ced2f => {
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x4ceea7; continue;
 }
 0x4ced3c => {
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x5u32; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4ced4c; continue;
 }
 0x4ced4c => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4ceda0; continue; }
  pc = 0x4ced57; continue;
 }
 0x4ced57 => {
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebx); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4ced68; continue;
 }
 0x4ced68 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r16(0x0u32.wrapping_add(cpu.eax)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.r16(0x0u32.wrapping_add(cpu.ecx)) as u32; cpu.ecx = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0xfffffffcu32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.push(v); }
  cpu.push(0x4ced86); f_004ce858(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4ced93; continue; }
  pc = 0x4ced8d; continue;
 }
 0x4ced8d => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u16 = cpu.inc16(cpu.r16(0x0u32.wrapping_add(cpu.eax))); cpu.w16(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4ced93; continue;
 }
 0x4ced93 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)).wrapping_add(0x2u32); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)).wrapping_sub(0x2u32); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.dec32(cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x4ced68; continue; }
  pc = 0x4ceda0; continue;
 }
 0x4ceda0 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)).wrapping_add(0x2u32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.dec32(cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4ced4c; continue; }
  pc = 0x4cedb0; continue;
 }
 0x4cedb0 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)).wrapping_add(0xc002u32); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub16(cpu.r16(0x8u32.wrapping_add(cpu.ebp)), 0x0u16); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4cede3; continue; }
  pc = 0x4cedbe; continue;
 }
 0x4cedbe => {
  { cpu.and8(cpu.r8(0xffffffe7u32.wrapping_add(cpu.ebp)), 0x80u8); }
  if !cpu.zf { pc = 0x4ceddc; continue; }
  pc = 0x4cedc4; continue;
 }
 0x4cedc4 => {
  { let v: u32 = 0xffffffdcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4cedcd); f_004ce8d7(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)).wrapping_add(0xffffu32); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub16(cpu.r16(0x8u32.wrapping_add(cpu.ebp)), 0x0u16); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4cedbe; continue; }
  pc = 0x4ceddc; continue;
 }
 0x4ceddc => {
  { cpu.sub16(cpu.r16(0x8u32.wrapping_add(cpu.ebp)), 0x0u16); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4cee1c; continue; }
  pc = 0x4cede3; continue;
 }
 0x4cede3 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)).wrapping_add(0xffffu32); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub16(cpu.r16(0x8u32.wrapping_add(cpu.ebp)), 0x0u16); }
  if (cpu.sf == cpu.of) { pc = 0x4cee1c; continue; }
  pc = 0x4cedf1; continue;
 }
 0x4cedf1 => {
  { let v: u32 = cpu.r16(0x8u32.wrapping_add(cpu.ebp)) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)).wrapping_add(cpu.eax); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x4cedfc; continue;
 }
 0x4cedfc => {
  { cpu.and8(cpu.r8(0xffffffdcu32.wrapping_add(cpu.ebp)), 0x1u8); }
  if cpu.zf { pc = 0x4cee05; continue; }
  pc = 0x4cee02; continue;
 }
 0x4cee02 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4cee05; continue;
 }
 0x4cee05 => {
  { let v: u32 = 0xffffffdcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4cee0e); f_004ce905(cpu);
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4cedfc; continue; }
  pc = 0x4cee12; continue;
 }
 0x4cee12 => {
  { cpu.sub32(cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x4cee1c; continue; }
  pc = 0x4cee18; continue;
 }
 0x4cee18 => {
  { let v: u8 = cpu.r8(0xffffffdcu32.wrapping_add(cpu.ebp)) | 0x1u8; cpu.w8(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4cee1c; continue;
 }
 0x4cee1c => {
  { cpu.sub16(cpu.r16(0xffffffdcu32.wrapping_add(cpu.ebp)), 0x8000u16); }
  if (!cpu.cf && !cpu.zf) { pc = 0x4cee33; continue; }
  pc = 0x4cee24; continue;
 }
 0x4cee24 => {
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x1ffffu32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x18000u32); }
  if !cpu.zf { pc = 0x4cee68; continue; }
  pc = 0x4cee33; continue;
 }
 0x4cee33 => {
  { cpu.sub32(cpu.r32(0xffffffdeu32.wrapping_add(cpu.ebp)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x4cee65; continue; }
  pc = 0x4cee39; continue;
 }
 0x4cee39 => {
  { let v: u32 = cpu.r32(0xffffffdeu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xffffffdeu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xffffffe2u32.wrapping_add(cpu.ebp)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x4cee60; continue; }
  pc = 0x4cee43; continue;
 }
 0x4cee43 => {
  { let v: u32 = cpu.r32(0xffffffe2u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xffffffe2u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub16(cpu.r16(0xffffffe6u32.wrapping_add(cpu.ebp)), 0xffffu16); }
  if !cpu.zf { pc = 0x4cee5a; continue; }
  pc = 0x4cee4f; continue;
 }
 0x4cee4f => {
  { let v: u32 = cpu.inc32(cpu.r32(0x8u32.wrapping_add(cpu.ebp))); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = 0x8000u16; cpu.w16(0xffffffe6u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4cee68; continue;
 }
 0x4cee5a => {
  { let v: u16 = cpu.inc16(cpu.r16(0xffffffe6u32.wrapping_add(cpu.ebp))); cpu.w16(0xffffffe6u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4cee68; continue;
 }
 0x4cee60 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffe2u32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffe2u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4cee68; continue;
 }
 0x4cee65 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffdeu32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffdeu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4cee68; continue;
 }
 0x4cee68 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub16((cpu.eax as u16), 0x7fffu16); }
  if !cpu.cf { pc = 0x4cee8c; continue; }
  pc = 0x4cee71; continue;
 }
 0x4cee71 => {
  { let v: u16 = cpu.r16(0xffffffdeu32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.edi); cpu.eax = v; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x2u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x6u32.wrapping_add(cpu.esi), v); }
  pc = 0x4cee86; continue;
 }
 0x4cee86 => {
  { let v: u16 = (cpu.eax as u16); cpu.w16(0xau32.wrapping_add(cpu.esi), v); }
  pc = 0x4ceea7; continue;
 }
 0x4cee8c => {
  { let v: u16 = cpu.neg16((cpu.edi as u16)); cpu.edi = (cpu.edi & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.sbb32(cpu.edi, cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)) & 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edi & 0x80000000u32; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x7fff8000u32); cpu.edi = v; }
  { let v: u32 = cpu.and32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), 0x0u32); cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x4ceea7; continue;
 }
 0x4ceea7 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004ceeac(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4ceeac); }
 let mut pc: u32 = 0x4ceeac;
 loop { match pc {
 0x4ceeac => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x4ff850u32; cpu.ebx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ebx.wrapping_sub(0x60u32); cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if cpu.zf { pc = 0x4cef25; continue; }
  pc = 0x4ceec2; continue;
 }
 0x4ceec2 => {
  if (cpu.sf == cpu.of) { pc = 0x4ceed4; continue; }
  pc = 0x4ceec4; continue;
 }
 0x4ceec4 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x4ff9b0u32; cpu.ebx = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx.wrapping_sub(0x60u32); cpu.ebx = v; }
  pc = 0x4ceed4; continue;
 }
 0x4ceed4 => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if !cpu.zf { pc = 0x4ceedf; continue; }
  pc = 0x4ceed9; continue;
 }
 0x4ceed9 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4ceedf; continue;
 }
 0x4ceedf => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if cpu.zf { pc = 0x4cef25; continue; }
  pc = 0x4ceee4; continue;
 }
 0x4ceee4 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x4ceee6; continue;
 }
 0x4ceee6 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x54u32); cpu.ebx = v; }
  { let v: u32 = cpu.sar32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 3u32); cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax & 0x7u32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.zf { pc = 0x4cef1e; continue; }
  pc = 0x4ceef7; continue;
 }
 0x4ceef7 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(4))), 0x8000u16); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.esi = v; }
  if cpu.cf { pc = 0x4cef11; continue; }
  pc = 0x4cef05; continue;
 }
 0x4cef05 => {
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { cpu.movs(4, false); }
  { cpu.movs(4, false); }
  { cpu.movs(4, false); }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff6u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff6u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.esi = v; }
  pc = 0x4cef11; continue;
 }
 0x4cef11 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4cef1a); f_004cec8c(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x4cef1e; continue;
 }
 0x4cef1e => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if !cpu.zf { pc = 0x4ceee6; continue; }
  pc = 0x4cef23; continue;
 }
 0x4cef23 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x4cef25; continue;
 }
 0x4cef25 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cef28(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cef28); }
 let mut pc: u32 = 0x4cef28;
 loop { match pc {
 0x4cef28 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d7388u32; cpu.push(v); }
  { let v = 0x4c69c4u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x1cu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x9b3ef0u32); cpu.eax = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if !cpu.zf { pc = 0x4cef97; continue; }
  pc = 0x4cef59; continue;
 }
 0x4cef59 => {
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x4d6b00u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x4d5064u32); cpu.push(0x4cef6d); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4cef75; continue; }
  pc = 0x4cef71; continue;
 }
 0x4cef71 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x4cef92; continue;
 }
 0x4cef75 => {
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x4d6afcu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x4d5060u32); cpu.push(0x4cef87); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4cf0d9; continue; }
  pc = 0x4cef8f; continue;
 }
 0x4cef8f => {
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x4cef92; continue;
 }
 0x4cef92 => {
  { let v: u32 = cpu.eax; cpu.w32(0x9b3ef0u32, v); }
  pc = 0x4cef97; continue;
 }
 0x4cef97 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x4cefb3; continue; }
  pc = 0x4cef9c; continue;
 }
 0x4cef9c => {
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4d5064u32); cpu.push(0x4cefae); cpu.call(t);
  pc = 0x4cf0db; continue;
 }
 0x4cefb3 => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x4cf0d9; continue; }
  pc = 0x4cefbc; continue;
 }
 0x4cefbc => {
  { cpu.sub32(cpu.r32(0x18u32.wrapping_add(cpu.ebp)), cpu.edi); }
  if !cpu.zf { pc = 0x4cefc9; continue; }
  pc = 0x4cefc1; continue;
 }
 0x4cefc1 => {
  { let v: u32 = cpu.r32(0x9b3c40u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4cefc9; continue;
 }
 0x4cefc9 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x220u32; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4d5128u32); cpu.push(0x4cefe1); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if cpu.zf { pc = 0x4cf0d9; continue; }
  pc = 0x4cefee; continue;
 }
 0x4cefee => {
  { let v: u32 = cpu.edi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax.wrapping_add(0x3u32); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) & 0xfcu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.push(0x4ceffb); f_004c2920(cpu);
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4cf00b); f_004cb8e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4cf027; continue;
 }
 0x4cf027 => {
  { cpu.sub32(cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)), cpu.edi); }
  if cpu.zf { pc = 0x4cf0d9; continue; }
  pc = 0x4cf030; continue;
 }
 0x4cf030 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x220u32; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4d5128u32); cpu.push(0x4cf04a); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4cf0d9; continue; }
  pc = 0x4cf052; continue;
 }
 0x4cf052 => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x2u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x3u32); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) & 0xfcu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.push(0x4cf067); f_004c2920(cpu);
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4cf07c; continue;
 }
 0x4cf07c => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if cpu.zf { pc = 0x4cf0d9; continue; }
  pc = 0x4cf084; continue;
 }
 0x4cf084 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if !cpu.zf { pc = 0x4cf090; continue; }
  pc = 0x4cf08b; continue;
 }
 0x4cf08b => {
  { let v: u32 = cpu.r32(0x9b3c30u32); cpu.eax = v; }
  pc = 0x4cf090; continue;
 }
 0x4cf090 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(1)); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ebx.wrapping_mul(1)); cpu.esi = v; }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)) | 0xffffu16; cpu.w16(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = cpu.r16(0xfffffffeu32.wrapping_add(cpu.esi)) | 0xffffu16; cpu.w16(0xfffffffeu32.wrapping_add(cpu.esi), v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4d5060u32); cpu.push(0x4cf0b5); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.esi)), 0xffffu16); }
  if cpu.zf { pc = 0x4cf0d9; continue; }
  pc = 0x4cf0c0; continue;
 }
 0x4cf0c0 => {
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.esi)), 0xffffu16); }
  if !cpu.zf { pc = 0x4cf0d9; continue; }
  pc = 0x4cf0c7; continue;
 }
 0x4cf0c7 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4cf0d1); f_004c2c00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x4cf0db; continue;
 }
 0x4cf0d9 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4cf0db; continue;
 }
 0x4cf0db => {
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cf014(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cf014); }
 let mut pc: u32 = 0x4cf014;
 loop { match pc {
 0x4cf014 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cf018(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cf018); }
 let mut pc: u32 = 0x4cf018;
 loop { match pc {
 0x4cf018 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esp = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { cpu.sub32(cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)), cpu.edi); }
  if cpu.zf { pc = 0x4cf0d9; continue; }
  pc = 0x4cf030; continue;
 }
 0x4cf030 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x220u32; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4d5128u32); cpu.push(0x4cf04a); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4cf0d9; continue; }
  pc = 0x4cf052; continue;
 }
 0x4cf052 => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x2u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x3u32); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) & 0xfcu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.push(0x4cf067); f_004c2920(cpu);
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4cf07c; continue;
 }
 0x4cf07c => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if cpu.zf { pc = 0x4cf0d9; continue; }
  pc = 0x4cf084; continue;
 }
 0x4cf084 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if !cpu.zf { pc = 0x4cf090; continue; }
  pc = 0x4cf08b; continue;
 }
 0x4cf08b => {
  { let v: u32 = cpu.r32(0x9b3c30u32); cpu.eax = v; }
  pc = 0x4cf090; continue;
 }
 0x4cf090 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(1)); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ebx.wrapping_mul(1)); cpu.esi = v; }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)) | 0xffffu16; cpu.w16(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = cpu.r16(0xfffffffeu32.wrapping_add(cpu.esi)) | 0xffffu16; cpu.w16(0xfffffffeu32.wrapping_add(cpu.esi), v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4d5060u32); cpu.push(0x4cf0b5); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.esi)), 0xffffu16); }
  if cpu.zf { pc = 0x4cf0d9; continue; }
  pc = 0x4cf0c0; continue;
 }
 0x4cf0c0 => {
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.esi)), 0xffffu16); }
  if !cpu.zf { pc = 0x4cf0d9; continue; }
  pc = 0x4cf0c7; continue;
 }
 0x4cf0c7 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4cf0d1); f_004c2c00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x4cf0db; continue;
 }
 0x4cf0d9 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4cf0db; continue;
 }
 0x4cf0db => {
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cf071(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cf071); }
 let mut pc: u32 = 0x4cf071;
 loop { match pc {
 0x4cf071 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cf075(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cf075); }
 let mut pc: u32 = 0x4cf075;
 loop { match pc {
 0x4cf075 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esp = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if cpu.zf { pc = 0x4cf0d9; continue; }
  pc = 0x4cf084; continue;
 }
 0x4cf084 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if !cpu.zf { pc = 0x4cf090; continue; }
  pc = 0x4cf08b; continue;
 }
 0x4cf08b => {
  { let v: u32 = cpu.r32(0x9b3c30u32); cpu.eax = v; }
  pc = 0x4cf090; continue;
 }
 0x4cf090 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(1)); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ebx.wrapping_mul(1)); cpu.esi = v; }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)) | 0xffffu16; cpu.w16(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = cpu.r16(0xfffffffeu32.wrapping_add(cpu.esi)) | 0xffffu16; cpu.w16(0xfffffffeu32.wrapping_add(cpu.esi), v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4d5060u32); cpu.push(0x4cf0b5); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub16(cpu.r16(0xfffffffeu32.wrapping_add(cpu.esi)), 0xffffu16); }
  if cpu.zf { pc = 0x4cf0d9; continue; }
  pc = 0x4cf0c0; continue;
 }
 0x4cf0c0 => {
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.esi)), 0xffffu16); }
  if !cpu.zf { pc = 0x4cf0d9; continue; }
  pc = 0x4cf0c7; continue;
 }
 0x4cf0c7 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4cf0d1); f_004c2c00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x4cf0db; continue;
 }
 0x4cf0d9 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4cf0db; continue;
 }
 0x4cf0db => {
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cf0f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cf0f0); }
 let mut pc: u32 = 0x4cf0f0;
 loop { match pc {
 0x4cf0f0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.or32(cpu.ecx, cpu.ecx); cpu.ecx = v; }
  if cpu.zf { pc = 0x4cf1ea; continue; }
  pc = 0x4cf101; continue;
 }
 0x4cf101 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = 0x9b3c28u32; cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.eax)), 0x0u32); }
  if !cpu.zf { pc = 0x4cf161; continue; }
  pc = 0x4cf113; continue;
 }
 0x4cf113 => {
  { let v: u8 = 0x41u8; cpu.ebx = (cpu.ebx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = 0x5au8; cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = 0x20u8; cpu.edx = (cpu.edx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx); cpu.ecx = v; }
  pc = 0x4cf11c; continue;
 }
 0x4cf11c => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = cpu.or8(((cpu.eax >> 8) as u8), ((cpu.eax >> 8) as u8)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x4cf145; continue; }
  pc = 0x4cf124; continue;
 }
 0x4cf124 => {
  { let v: u8 = cpu.or8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x4cf145; continue; }
  pc = 0x4cf128; continue;
 }
 0x4cf128 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub8(((cpu.eax >> 8) as u8), ((cpu.ebx >> 8) as u8)); }
  if cpu.cf { pc = 0x4cf134; continue; }
  pc = 0x4cf12e; continue;
 }
 0x4cf12e => {
  { cpu.sub8(((cpu.eax >> 8) as u8), (cpu.ebx as u8)); }
  if (!cpu.cf && !cpu.zf) { pc = 0x4cf134; continue; }
  pc = 0x4cf132; continue;
 }
 0x4cf132 => {
  { let v: u8 = ((cpu.eax >> 8) as u8).wrapping_add(((cpu.edx >> 8) as u8)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  pc = 0x4cf134; continue;
 }
 0x4cf134 => {
  { cpu.sub8((cpu.eax as u8), ((cpu.ebx >> 8) as u8)); }
  if cpu.cf { pc = 0x4cf13e; continue; }
  pc = 0x4cf138; continue;
 }
 0x4cf138 => {
  { cpu.sub8((cpu.eax as u8), (cpu.ebx as u8)); }
  if (!cpu.cf && !cpu.zf) { pc = 0x4cf13e; continue; }
  pc = 0x4cf13c; continue;
 }
 0x4cf13c => {
  { let v: u8 = (cpu.eax as u8).wrapping_add(((cpu.edx >> 8) as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x4cf13e; continue;
 }
 0x4cf13e => {
  { cpu.sub8(((cpu.eax >> 8) as u8), (cpu.eax as u8)); }
  if !cpu.zf { pc = 0x4cf14f; continue; }
  pc = 0x4cf142; continue;
 }
 0x4cf142 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4cf11c; continue; }
  pc = 0x4cf145; continue;
 }
 0x4cf145 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.sub8(((cpu.eax >> 8) as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x4cf1ea; continue; }
  pc = 0x4cf14f; continue;
 }
 0x4cf14f => {
  { let v: u32 = 0xffffffffu32; cpu.ecx = v; }
  if cpu.cf { pc = 0x4cf1ea; continue; }
  pc = 0x4cf15a; continue;
 }
 0x4cf15a => {
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  pc = 0x4cf1ea; continue;
 }
 0x4cf161 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xd3f8c8u32)); cpu.w32(0xd3f8c8u32, v); }
  { cpu.sub32(cpu.r32(0xd3f8c4u32), 0x0u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4cf175; continue; }
  pc = 0x4cf171; continue;
 }
 0x4cf171 => {
  { let v = 0x0u32; cpu.push(v); }
  pc = 0x4cf18e; continue;
 }
 0x4cf175 => {
  { let v: u32 = cpu.dec32(cpu.r32(0xd3f8c8u32)); cpu.w32(0xd3f8c8u32, v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v = 0x13u32; cpu.push(v); }
  cpu.push(0x4cf185); f_004c5a9a(cpu);
  { let v: u32 = 0x1u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  pc = 0x4cf18e; continue;
 }
 0x4cf18e => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.edi; cpu.edi = v; }
  pc = 0x4cf194; continue;
 }
 0x4cf194 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x4cf1bf; continue; }
  pc = 0x4cf19c; continue;
 }
 0x4cf19c => {
  { let v: u32 = cpu.or32(cpu.ebx, cpu.ebx); cpu.ebx = v; }
  if cpu.zf { pc = 0x4cf1bf; continue; }
  pc = 0x4cf1a0; continue;
 }
 0x4cf1a0 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4cf1aa); f_004c27dd(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  cpu.push(0x4cf1b4); f_004c27dd(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if !cpu.zf { pc = 0x4cf1c5; continue; }
  pc = 0x4cf1bc; continue;
 }
 0x4cf1bc => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4cf194; continue; }
  pc = 0x4cf1bf; continue;
 }
 0x4cf1bf => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x4cf1ce; continue; }
  pc = 0x4cf1c5; continue;
 }
 0x4cf1c5 => {
  { let v: u32 = 0xffffffffu32; cpu.ecx = v; }
  if cpu.cf { pc = 0x4cf1ce; continue; }
  pc = 0x4cf1cc; continue;
 }
 0x4cf1cc => {
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  pc = 0x4cf1ce; continue;
 }
 0x4cf1ce => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x4cf1dc; continue; }
  pc = 0x4cf1d3; continue;
 }
 0x4cf1d3 => {
  { let v: u32 = cpu.dec32(cpu.r32(0xd3f8c8u32)); cpu.w32(0xd3f8c8u32, v); }
  pc = 0x4cf1ea; continue;
 }
 0x4cf1dc => {
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v = 0x13u32; cpu.push(v); }
  cpu.push(0x4cf1e5); f_004c5afb(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  pc = 0x4cf1ea; continue;
 }
 0x4cf1ea => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cf1f1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cf1f1); }
 let mut pc: u32 = 0x4cf1f1;
 loop { match pc {
 0x4cf1f1 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { cpu.sub32(cpu.r32(0xd3e55cu32), 0x0u32); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  if !cpu.zf { pc = 0x4cf20e; continue; }
  pc = 0x4cf1ff; continue;
 }
 0x4cf1ff => {
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4cf20a); f_004c2530(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4cf284; continue;
 }
 0x4cf20e => {
  { let v = 0x19u32; cpu.push(v); }
  cpu.push(0x4cf215); f_004c5a9a(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4cf219; continue;
 }
 0x4cf219 => {
  { let v: u16 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) as u16; cpu.ebx = (cpu.ebx & 0xffff0000) | v as u32; }
  { cpu.and16((cpu.ebx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x4cf26c; continue; }
  pc = 0x4cf222; continue;
 }
 0x4cf222 => {
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { cpu.and8(cpu.r8(0xd3e661u32.wrapping_add(cpu.eax)), 0x4u8); }
  if cpu.zf { pc = 0x4cf248; continue; }
  pc = 0x4cf22e; continue;
 }
 0x4cf22e => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x4cf253; continue; }
  pc = 0x4cf236; continue;
 }
 0x4cf236 => {
  { let v: u32 = (cpu.ebx as u16) as u32; cpu.ecx = v; }
  { let v: u32 = (cpu.eax as u8) as u32; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 8u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx | cpu.eax; cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if cpu.zf { pc = 0x4cf25f; continue; }
  pc = 0x4cf246; continue;
 }
 0x4cf246 => {
  pc = 0x4cf250; continue;
 }
 0x4cf248 => {
  { let v: u32 = (cpu.ebx as u16) as u32; cpu.eax = v; }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), cpu.eax); }
  if cpu.zf { pc = 0x4cf26c; continue; }
  pc = 0x4cf250; continue;
 }
 0x4cf250 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x4cf219; continue;
 }
 0x4cf253 => {
  { let v = 0x19u32; cpu.push(v); }
  cpu.push(0x4cf25a); f_004c5afb(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4cf284; continue;
 }
 0x4cf25f => {
  { let v = 0x19u32; cpu.push(v); }
  cpu.push(0x4cf266); f_004c5afb(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.esi); cpu.eax = v; }
  pc = 0x4cf284; continue;
 }
 0x4cf26c => {
  { let v = 0x19u32; cpu.push(v); }
  cpu.push(0x4cf273); f_004c5afb(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = (cpu.ebx as u16) as u32; cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = !cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, cpu.esi); cpu.eax = v; }
  pc = 0x4cf284; continue;
 }
 0x4cf284 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cf288(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cf288); }
 let mut pc: u32 = 0x4cf288;
 loop { match pc {
 0x4cf288 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x4cf2af; continue; }
  pc = 0x4cf291; continue;
 }
 0x4cf291 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4cf297); f_004c7e00(cpu);
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4cf29e); f_004c3a16(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x4cf2af; continue; }
  pc = 0x4cf2a4; continue;
 }
 0x4cf2a4 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4cf2ab); f_004ca6c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4cf2af => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cf2b3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cf2b3); }
 let mut pc: u32 = 0x4cf2b3;
 loop { match pc {
 0x4cf2b3 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0x1004u32; cpu.eax = v; }
  cpu.push(0x4cf2c0); f_004c2920(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4cf2cf); f_004c9026(cpu);
  { let v: u32 = cpu.ebx | 0xffffffffu32; cpu.ebx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x4cf3d2; continue; }
  pc = 0x4cf2e0; continue;
 }
 0x4cf2e0 => {
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4cf2eb); f_004c9026(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x4cf3d2; continue; }
  pc = 0x4cf2f6; continue;
 }
 0x4cf2f6 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4cf375; continue; }
  pc = 0x4cf300; continue;
 }
 0x4cf300 => {
  { let v: u32 = 0x1000u32; cpu.ebx = v; }
  { let v: u32 = 0xffffeffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4cf313); f_004cb8e0(cpu);
  { let v = 0x8000u32; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4cf320); f_004cf3d8(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4cf326; continue;
 }
 0x4cf326 => {
  { cpu.sub32(cpu.edi, cpu.ebx); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  if (cpu.sf == cpu.of) { pc = 0x4cf32e; continue; }
  pc = 0x4cf32c; continue;
 }
 0x4cf32c => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x4cf32e; continue;
 }
 0x4cf32e => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffeffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4cf33e); f_004c9e35(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x4cf34e; continue; }
  pc = 0x4cf346; continue;
 }
 0x4cf346 => {
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4cf366; continue; }
  pc = 0x4cf34c; continue;
 }
 0x4cf34c => {
  pc = 0x4cf326; continue;
 }
 0x4cf34e => {
  cpu.push(0x4cf353); f_004c3dac(cpu);
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x5u32); }
  if !cpu.zf { pc = 0x4cf363; continue; }
  pc = 0x4cf358; continue;
 }
 0x4cf358 => {
  cpu.push(0x4cf35d); f_004c3da3(cpu);
  { let v: u32 = 0xdu32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4cf363; continue;
 }
 0x4cf363 => {
  { let v: u32 = cpu.esi | 0xffffffffu32; cpu.esi = v; }
  pc = 0x4cf366; continue;
 }
 0x4cf366 => {
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4cf371); f_004cf3d8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4cf3bd; continue;
 }
 0x4cf375 => {
  if (cpu.sf == cpu.of) { pc = 0x4cf3bd; continue; }
  pc = 0x4cf377; continue;
 }
 0x4cf377 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4cf384); f_004c9026(cpu);
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4cf38c); f_004cd50b(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4d50e0u32); cpu.push(0x4cf396); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.neg32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.sbb32(cpu.esi, cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.neg32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if !cpu.zf { pc = 0x4cf3bd; continue; }
  pc = 0x4cf3a3; continue;
 }
 0x4cf3a3 => {
  cpu.push(0x4cf3a8); f_004c3da3(cpu);
  { let v: u32 = 0xdu32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  let t = cpu.r32(0x4d50acu32); cpu.push(0x4cf3b4); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  cpu.push(0x4cf3bb); f_004c3dac(cpu);
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4cf3bd; continue;
 }
 0x4cf3bd => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4cf3ca); f_004c9026(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x4cf3d4; continue;
 }
 0x4cf3d2 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  pc = 0x4cf3d4; continue;
 }
 0x4cf3d4 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cf3d8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cf3d8); }
 let mut pc: u32 = 0x4cf3d8;
 loop { match pc {
 0x4cf3d8 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { let v: u32 = 0x8000u32; cpu.esi = v; }
  { let v: u32 = cpu.r32(0xd3e7a0u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x80u32; cpu.eax = v; }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.esp)), cpu.esi); }
  if !cpu.zf { pc = 0x4cf40e; continue; }
  pc = 0x4cf409; continue;
 }
 0x4cf409 => {
  { let v: u8 = (cpu.ecx as u8) & 0x7fu8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  pc = 0x4cf41b; continue;
 }
 0x4cf40e => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.esp)), 0x4000u32); }
  if !cpu.zf { pc = 0x4cf429; continue; }
  pc = 0x4cf418; continue;
 }
 0x4cf418 => {
  { let v: u8 = (cpu.ecx as u8) | 0x80u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  pc = 0x4cf41b; continue;
 }
 0x4cf41b => {
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u16 = (cpu.eax as u16) & 0xc000u16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4cf429 => {
  cpu.push(0x4cf42e); f_004c3da3(cpu);
  { let v: u32 = 0x16u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cf440(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cf440); }
 let mut pc: u32 = 0x4cf440;
 loop { match pc {
 0x4cf440 => {
  pc = cpu.r32(0x4d5140u32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cf446(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cf446); }
 let mut pc: u32 = 0x4cf446;
 loop { match pc {
 0x4cf446 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x4cf44e); f_004c5a9a(cpu);
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x4cf457); f_004cf467(cpu);
  { let v = 0xcu32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  cpu.push(0x4cf460); f_004c5afb(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cf467(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cf467); }
 let mut pc: u32 = 0x4cf467;
 loop { match pc {
 0x4cf467 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.sub32(cpu.r32(0xd3f8d0u32), cpu.ebp); }
  { let v = cpu.edi; cpu.push(v); }
  if cpu.zf { pc = 0x4cf4ef; continue; }
  pc = 0x4cf475; continue;
 }
 0x4cf475 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4cf47f); f_004c7e00(cpu);
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4cf486); f_004c3a16(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub32(cpu.esi, cpu.ebp); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x4cf4ef; continue; }
  pc = 0x4cf48e; continue;
 }
 0x4cf48e => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4cf495); f_004ca6c0(cpu);
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4cf49d); f_004cd026(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4cf4ef; continue; }
  pc = 0x4cf4a4; continue;
 }
 0x4cf4a4 => {
  { cpu.sub32(cpu.r32(0x9b3b90u32), cpu.ebp); }
  if cpu.zf { pc = 0x4cf4f4; continue; }
  pc = 0x4cf4ac; continue;
 }
 0x4cf4ac => {
  { let v: u32 = cpu.r32(0x4d5130u32); cpu.edi = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4cf4bc); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebp); }
  if cpu.zf { pc = 0x4cf4ef; continue; }
  pc = 0x4cf4c2; continue;
 }
 0x4cf4c2 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4cf4cb); f_004c3a16(cpu);
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.ebp, cpu.ebp); }
  if cpu.zf { pc = 0x4cf4ef; continue; }
  pc = 0x4cf4d2; continue;
 }
 0x4cf4d2 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4cf4dd); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4cf4ef; continue; }
  pc = 0x4cf4e1; continue;
 }
 0x4cf4e1 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x4cf4e9); f_004cfa12(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x4cf4f4; continue; }
  pc = 0x4cf4ef; continue;
 }
 0x4cf4ef => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x4cf4f6; continue;
 }
 0x4cf4f4 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4cf4f6; continue;
 }
 0x4cf4f6 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cf4fb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cf4fb); }
 let mut pc: u32 = 0x4cf4fb;
 loop { match pc {
 0x4cf4fb => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { cpu.sub8(cpu.r8(0x1u32.wrapping_add(cpu.esi)), 0x3au8); }
  if !cpu.zf { pc = 0x4cf515; continue; }
  pc = 0x4cf512; continue;
 }
 0x4cf512 => {
  { let v: u32 = 0x2u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  pc = 0x4cf515; continue;
 }
 0x4cf515 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), 0x5cu8); }
  if cpu.zf { pc = 0x4cf521; continue; }
  pc = 0x4cf51c; continue;
 }
 0x4cf51c => {
  { cpu.sub8((cpu.edx as u8), 0x2fu8); }
  if !cpu.zf { pc = 0x4cf527; continue; }
  pc = 0x4cf521; continue;
 }
 0x4cf521 => {
  { cpu.sub8(cpu.r8(0x1u32.wrapping_add(cpu.ecx)), 0x0u8); }
  if cpu.zf { pc = 0x4cf534; continue; }
  pc = 0x4cf527; continue;
 }
 0x4cf527 => {
  { cpu.and8((cpu.eax as u8), 0x10u8); }
  if !cpu.zf { pc = 0x4cf534; continue; }
  pc = 0x4cf52b; continue;
 }
 0x4cf52b => {
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  { let v: u32 = 0x8000u32; cpu.edi = v; }
  if !cpu.zf { pc = 0x4cf539; continue; }
  pc = 0x4cf534; continue;
 }
 0x4cf534 => {
  { let v: u32 = 0x4040u32; cpu.edi = v; }
  pc = 0x4cf539; continue;
 }
 0x4cf539 => {
  { let v: u8 = !(cpu.eax as u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x1u32; cpu.eax = v; }
  { let v = 0x2eu32; cpu.push(v); }
  { let v: u8 = (cpu.eax as u8) | 0x2u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.shl32(cpu.eax, 7u32); cpu.eax = v; }
  { let v: u32 = cpu.edi | cpu.eax; cpu.edi = v; }
  cpu.push(0x4cf54d); f_004cfdfd(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x4cf59c; continue; }
  pc = 0x4cf555; continue;
 }
 0x4cf555 => {
  { let v = 0x4d73b8u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4cf560); f_004cfc68(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x4cf599; continue; }
  pc = 0x4cf566; continue;
 }
 0x4cf566 => {
  { let v = 0x4d73b0u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4cf571); f_004cfc68(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x4cf599; continue; }
  pc = 0x4cf577; continue;
 }
 0x4cf577 => {
  { let v = 0x4d73a8u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4cf582); f_004cfc68(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x4cf599; continue; }
  pc = 0x4cf588; continue;
 }
 0x4cf588 => {
  { let v = 0x4d73a0u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4cf593); f_004cfc68(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4cf59c; continue; }
  pc = 0x4cf599; continue;
 }
 0x4cf599 => {
  { let v: u32 = cpu.edi | 0x40u32; cpu.edi = v; }
  pc = 0x4cf59c; continue;
 }
 0x4cf59c => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.shr32(cpu.eax, 3u32); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x38u32; cpu.eax = v; }
  { let v: u32 = cpu.edi | cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.shr32(cpu.eax, 6u32); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x7u32; cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.edi); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cf5b3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cf5b3); }
 let mut pc: u32 = 0x4cf5b3;
 loop { match pc {
 0x4cf5b3 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x264u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x4d73c4u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4cf5cd); f_004cff8f(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4cf5e6; continue; }
  pc = 0x4cf5d3; continue;
 }
 0x4cf5d3 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub8(cpu.r8(0x1u32.wrapping_add(cpu.esi)), 0x3au8); }
  if !cpu.zf { pc = 0x4cf60e; continue; }
  pc = 0x4cf5db; continue;
 }
 0x4cf5db => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x4cf5ff; continue; }
  pc = 0x4cf5e1; continue;
 }
 0x4cf5e1 => {
  { cpu.sub8(cpu.r8(0x2u32.wrapping_add(cpu.esi)), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x4cf5ff; continue; }
  pc = 0x4cf5e6; continue;
 }
 0x4cf5e6 => {
  cpu.push(0x4cf5eb); f_004c3da3(cpu);
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x4cf5f5); f_004c3dac(cpu);
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x4cf869; continue;
 }
 0x4cf5ff => {
  { let v: u32 = (cpu.eax as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4cf608); f_004cff14(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(0x60u32); cpu.eax = v; }
  pc = 0x4cf613; continue;
 }
 0x4cf60e => {
  cpu.push(0x4cf613); f_004c4355(cpu);
  pc = 0x4cf613; continue;
 }
 0x4cf613 => {
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xfffffea0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x4d5194u32); cpu.push(0x4cf624); cpu.call(t);
  { let v: u32 = cpu.edi | 0xffffffffu32; cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if !cpu.zf { pc = 0x4cf6dd; continue; }
  pc = 0x4cf632; continue;
 }
 0x4cf632 => {
  { let v = 0x4d73c0u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4cf63d); f_004cff8f(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x4cf6c7; continue; }
  pc = 0x4cf647; continue;
 }
 0x4cf647 => {
  { let v = 0x104u32; cpu.push(v); }
  { let v: u32 = 0xfffffd9cu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4cf659); f_004cfe6f(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x4cf6c7; continue; }
  pc = 0x4cf662; continue;
 }
 0x4cf662 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4cf668); f_004c7e00(cpu);
  { cpu.sub32(cpu.eax, 0x3u32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x4cf679; continue; }
  pc = 0x4cf66e; continue;
 }
 0x4cf66e => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4cf674); f_004cf86e(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x4cf6c7; continue; }
  pc = 0x4cf679; continue;
 }
 0x4cf679 => {
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x4d50f0u32); cpu.push(0x4cf680); cpu.call(t);
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.cf || cpu.zf) { pc = 0x4cf6c7; continue; }
  pc = 0x4cf685; continue;
 }
 0x4cf685 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x7bcu32; cpu.push(v); }
  { let v: u32 = 0x10u32; cpu.w32(0xfffffea0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffebcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffec0u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0xfffffeccu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x4cf6b3); f_004c8e9a(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  pc = 0x4cf815; continue;
 }
 0x4cf6c7 => {
  cpu.push(0x4cf6cc); f_004c3da3(cpu);
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x4cf6d6); f_004c3dac(cpu);
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4cf867; continue;
 }
 0x4cf6dd => {
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffeb4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4d5184u32); cpu.push(0x4cf6ee); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4cf851; continue; }
  pc = 0x4cf6f6; continue;
 }
 0x4cf6f6 => {
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4d5188u32); cpu.push(0x4cf704); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4cf851; continue; }
  pc = 0x4cf70c; continue;
 }
 0x4cf70c => {
  { let v: u32 = cpu.r16(0xfffffffcu32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r16(0xfffffffau32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r16(0xfffffff8u32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r16(0xfffffff6u32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r16(0xfffffff2u32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r16(0xfffffff0u32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4cf730); f_004c8e9a(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  { cpu.sub32(cpu.r32(0xfffffeacu32.wrapping_add(cpu.ebp)), cpu.ebx); }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  if !cpu.zf { pc = 0x4cf749; continue; }
  pc = 0x4cf741; continue;
 }
 0x4cf741 => {
  { cpu.sub32(cpu.r32(0xfffffeb0u32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if cpu.zf { pc = 0x4cf79f; continue; }
  pc = 0x4cf749; continue;
 }
 0x4cf749 => {
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffeacu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4d5184u32); cpu.push(0x4cf75a); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4cf851; continue; }
  pc = 0x4cf762; continue;
 }
 0x4cf762 => {
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4d5188u32); cpu.push(0x4cf770); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4cf851; continue; }
  pc = 0x4cf778; continue;
 }
 0x4cf778 => {
  { let v: u32 = cpu.r16(0xfffffffcu32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r16(0xfffffffau32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r16(0xfffffff8u32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r16(0xfffffff6u32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r16(0xfffffff2u32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r16(0xfffffff0u32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4cf79c); f_004c8e9a(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  pc = 0x4cf79f; continue;
 }
 0x4cf79f => {
  { cpu.sub32(cpu.r32(0xfffffea4u32.wrapping_add(cpu.ebp)), cpu.ebx); }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esi), v); }
  if !cpu.zf { pc = 0x4cf7b7; continue; }
  pc = 0x4cf7aa; continue;
 }
 0x4cf7aa => {
  { cpu.sub32(cpu.r32(0xfffffea8u32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if !cpu.zf { pc = 0x4cf7b7; continue; }
  pc = 0x4cf7b2; continue;
 }
 0x4cf7b2 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  pc = 0x4cf809; continue;
 }
 0x4cf7b7 => {
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffea4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4d5184u32); cpu.push(0x4cf7c8); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4cf851; continue; }
  pc = 0x4cf7d0; continue;
 }
 0x4cf7d0 => {
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4d5188u32); cpu.push(0x4cf7de); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4cf851; continue; }
  pc = 0x4cf7e2; continue;
 }
 0x4cf7e2 => {
  { let v: u32 = cpu.r16(0xfffffffcu32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r16(0xfffffffau32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r16(0xfffffff8u32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r16(0xfffffff6u32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r16(0xfffffff2u32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r16(0xfffffff0u32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4cf806); f_004c8e9a(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  pc = 0x4cf809; continue;
 }
 0x4cf809 => {
  { let v = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  let t = cpu.r32(0x4d5198u32); cpu.push(0x4cf815); cpu.call(t);
  pc = 0x4cf815; continue;
 }
 0x4cf815 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xfffffea0u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4cf823); f_004cf4fb(cpu);
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x6u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xfffffec0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u16 = 0x1u16; cpu.w16(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xau32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4cf869; continue;
 }
 0x4cf851 => {
  let t = cpu.r32(0x4d50acu32); cpu.push(0x4cf857); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4cf85d); f_004c3d30(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4d5198u32); cpu.push(0x4cf867); cpu.call(t);
  pc = 0x4cf867; continue;
 }
 0x4cf867 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x4cf869; continue;
 }
 0x4cf869 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cf86e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cf86e); }
 let mut pc: u32 = 0x4cf86e;
 loop { match pc {
 0x4cf86e => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4cf879); f_004c7e00(cpu);
  { cpu.sub32(cpu.eax, 0x5u32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.cf { pc = 0x4cf8da; continue; }
  pc = 0x4cf87f; continue;
 }
 0x4cf87f => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0x5cu8); }
  if cpu.zf { pc = 0x4cf889; continue; }
  pc = 0x4cf885; continue;
 }
 0x4cf885 => {
  { cpu.sub8((cpu.eax as u8), 0x2fu8); }
  if !cpu.zf { pc = 0x4cf8da; continue; }
  pc = 0x4cf889; continue;
 }
 0x4cf889 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0x5cu8); }
  if cpu.zf { pc = 0x4cf894; continue; }
  pc = 0x4cf890; continue;
 }
 0x4cf890 => {
  { cpu.sub8((cpu.eax as u8), 0x2fu8); }
  if !cpu.zf { pc = 0x4cf8da; continue; }
  pc = 0x4cf894; continue;
 }
 0x4cf894 => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = 0x3u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u8 = (cpu.edx as u8) ^ (cpu.edx as u8); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  pc = 0x4cf89c; continue;
 }
 0x4cf89c => {
  { cpu.sub8((cpu.ecx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x4cf8b0; continue; }
  pc = 0x4cf8a0; continue;
 }
 0x4cf8a0 => {
  { cpu.sub8((cpu.ecx as u8), 0x5cu8); }
  if cpu.zf { pc = 0x4cf8b0; continue; }
  pc = 0x4cf8a5; continue;
 }
 0x4cf8a5 => {
  { cpu.sub8((cpu.ecx as u8), 0x2fu8); }
  if cpu.zf { pc = 0x4cf8b0; continue; }
  pc = 0x4cf8aa; continue;
 }
 0x4cf8aa => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x4cf89c; continue;
 }
 0x4cf8b0 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x4cf8da; continue; }
  pc = 0x4cf8b4; continue;
 }
 0x4cf8b4 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x4cf8da; continue; }
  pc = 0x4cf8b9; continue;
 }
 0x4cf8b9 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x4cf8cc; continue; }
  pc = 0x4cf8bf; continue;
 }
 0x4cf8bf => {
  { cpu.sub8((cpu.ecx as u8), 0x5cu8); }
  if cpu.zf { pc = 0x4cf8cc; continue; }
  pc = 0x4cf8c4; continue;
 }
 0x4cf8c4 => {
  { cpu.sub8((cpu.ecx as u8), 0x2fu8); }
  if cpu.zf { pc = 0x4cf8cc; continue; }
  pc = 0x4cf8c9; continue;
 }
 0x4cf8c9 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x4cf8b9; continue;
 }
 0x4cf8cc => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x4cf8d5; continue; }
  pc = 0x4cf8d0; continue;
 }
 0x4cf8d0 => {
  { cpu.sub8(cpu.r8(0x1u32.wrapping_add(cpu.eax)), (cpu.edx as u8)); }
  if !cpu.zf { pc = 0x4cf8da; continue; }
  pc = 0x4cf8d5; continue;
 }
 0x4cf8d5 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4cf8da => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cf8de(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cf8de); }
 let mut pc: u32 = 0x4cf8de;
 loop { match pc {
 0x4cf8de => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x9b3c30u32), cpu.esi); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x4cf91c; continue; }
  pc = 0x4cf8f2; continue;
 }
 0x4cf8f2 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); }
  if cpu.zf { pc = 0x4cfa0e; continue; }
  pc = 0x4cf900; continue;
 }
 0x4cf900 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), 0x41u8); }
  if (cpu.sf != cpu.of) { pc = 0x4cf911; continue; }
  pc = 0x4cf907; continue;
 }
 0x4cf907 => {
  { cpu.sub8((cpu.ecx as u8), 0x5au8); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4cf911; continue; }
  pc = 0x4cf90c; continue;
 }
 0x4cf90c => {
  { let v: u8 = (cpu.ecx as u8).wrapping_add(0x20u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  pc = 0x4cf911; continue;
 }
 0x4cf911 => {
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edx)), 0x0u8); }
  if !cpu.zf { pc = 0x4cf900; continue; }
  pc = 0x4cf917; continue;
 }
 0x4cf917 => {
  pc = 0x4cfa0e; continue;
 }
 0x4cf91c => {
  { let v: u32 = 0xd3f8c8u32; cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x4d51d0u32); cpu.push(0x4cf928); cpu.call(t);
  { cpu.sub32(cpu.r32(0xd3f8c4u32), cpu.esi); }
  if cpu.zf { pc = 0x4cf948; continue; }
  pc = 0x4cf930; continue;
 }
 0x4cf930 => {
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x4d51ccu32); cpu.push(0x4cf937); cpu.call(t);
  { let v = 0x13u32; cpu.push(v); }
  cpu.push(0x4cf93e); f_004c5a9a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4cf94b; continue;
 }
 0x4cf948 => {
  { let v: u32 = cpu.esi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4cf94b; continue;
 }
 0x4cf94b => {
  { let v: u32 = cpu.r32(0x9b3c30u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if !cpu.zf { pc = 0x4cf991; continue; }
  pc = 0x4cf954; continue;
 }
 0x4cf954 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), cpu.esi); }
  if cpu.zf { pc = 0x4cf963; continue; }
  pc = 0x4cf959; continue;
 }
 0x4cf959 => {
  { let v = 0x13u32; cpu.push(v); }
  cpu.push(0x4cf960); f_004c5afb(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4cf96a; continue;
 }
 0x4cf963 => {
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x4d51ccu32); cpu.push(0x4cf96a); cpu.call(t);
  pc = 0x4cf96a; continue;
 }
 0x4cf96a => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); }
  if cpu.zf { pc = 0x4cfa0e; continue; }
  pc = 0x4cf978; continue;
 }
 0x4cf978 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), 0x41u8); }
  if (cpu.sf != cpu.of) { pc = 0x4cf989; continue; }
  pc = 0x4cf97f; continue;
 }
 0x4cf97f => {
  { cpu.sub8((cpu.ecx as u8), 0x5au8); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4cf989; continue; }
  pc = 0x4cf984; continue;
 }
 0x4cf984 => {
  { let v: u8 = (cpu.ecx as u8).wrapping_add(0x20u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  pc = 0x4cf989; continue;
 }
 0x4cf989 => {
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edx)), 0x0u8); }
  if !cpu.zf { pc = 0x4cf978; continue; }
  pc = 0x4cf98f; continue;
 }
 0x4cf98f => {
  pc = 0x4cfa0e; continue;
 }
 0x4cf991 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = 0x100u32; cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4cf9a8); f_004c7fa3(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x20u32); cpu.esp = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x4cf9ea; continue; }
  pc = 0x4cf9b1; continue;
 }
 0x4cf9b1 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4cf9b7); f_004c3a16(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x4cf9ea; continue; }
  pc = 0x4cf9bf; continue;
 }
 0x4cf9bf => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x9b3c30u32); cpu.push(v); }
  cpu.push(0x4cf9d6); f_004c7fa3(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x20u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4cf9ea; continue; }
  pc = 0x4cf9dd; continue;
 }
 0x4cf9dd => {
  { let v = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4cf9e8); f_004ca6c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4cf9ea; continue;
 }
 0x4cf9ea => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  if cpu.zf { pc = 0x4cf9fb; continue; }
  pc = 0x4cf9f1; continue;
 }
 0x4cf9f1 => {
  { let v = 0x13u32; cpu.push(v); }
  cpu.push(0x4cf9f8); f_004c5afb(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4cfa02; continue;
 }
 0x4cf9fb => {
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x4d51ccu32); cpu.push(0x4cfa02); cpu.call(t);
  pc = 0x4cfa02; continue;
 }
 0x4cfa02 => {
  { let v = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4cfa0a); f_004c377e(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4cfa0e; continue;
 }
 0x4cfa0e => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cfa12(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cfa12); }
 let mut pc: u32 = 0x4cfa12;
 loop { match pc {
 0x4cfa12 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), cpu.edi); }
  if cpu.zf { pc = 0x4cfa75; continue; }
  pc = 0x4cfa21; continue;
 }
 0x4cfa21 => {
  { let v = 0x3du32; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4cfa2b); f_004d00ce(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub32(cpu.esi, cpu.edi); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x4cfa75; continue; }
  pc = 0x4cfa33; continue;
 }
 0x4cfa33 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), cpu.esi); }
  if cpu.zf { pc = 0x4cfa75; continue; }
  pc = 0x4cfa38; continue;
 }
 0x4cfa38 => {
  { let v: u32 = cpu.r32(0x9b3b90u32); cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub16(cpu.r16(0x2u32.wrapping_add(cpu.esi)), (cpu.edi as u16)); }
  { let v: u8 = (cpu.zf) as u8; cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { cpu.sub32(cpu.eax, cpu.r32(0x9b3b94u32)); }
  if !cpu.zf { pc = 0x4cfa5a; continue; }
  pc = 0x4cfa4e; continue;
 }
 0x4cfa4e => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4cfa54); f_004cfc01(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x9b3b90u32, v); }
  pc = 0x4cfa5a; continue;
 }
 0x4cfa5a => {
  { cpu.sub32(cpu.eax, cpu.edi); }
  if !cpu.zf { pc = 0x4cfab7; continue; }
  pc = 0x4cfa5e; continue;
 }
 0x4cfa5e => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), cpu.edi); }
  { let v: u32 = cpu.r32(0x9b3b88u32); cpu.eax = v; }
  if cpu.zf { pc = 0x4cfa7d; continue; }
  pc = 0x4cfa68; continue;
 }
 0x4cfa68 => {
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x4cfa7d; continue; }
  pc = 0x4cfa6c; continue;
 }
 0x4cfa6c => {
  cpu.push(0x4cfa71); f_004d0066(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4cfab7; continue; }
  pc = 0x4cfa75; continue;
 }
 0x4cfa75 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x4cfa78; continue;
 }
 0x4cfa78 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4cfa7d => {
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if !cpu.zf { pc = 0x4cfb9e; continue; }
  pc = 0x4cfa85; continue;
 }
 0x4cfa85 => {
  { cpu.sub32(cpu.eax, cpu.edi); }
  if !cpu.zf { pc = 0x4cfaa4; continue; }
  pc = 0x4cfa89; continue;
 }
 0x4cfa89 => {
  { let v = 0x4u32; cpu.push(v); }
  cpu.push(0x4cfa90); f_004c3a16(cpu);
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x9b3b88u32, v); }
  if cpu.zf { pc = 0x4cfa75; continue; }
  pc = 0x4cfa9a; continue;
 }
 0x4cfa9a => {
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { cpu.sub32(cpu.r32(0x9b3b90u32), cpu.edi); }
  if !cpu.zf { pc = 0x4cfab7; continue; }
  pc = 0x4cfaa4; continue;
 }
 0x4cfaa4 => {
  { let v = 0x4u32; cpu.push(v); }
  cpu.push(0x4cfaab); f_004c3a16(cpu);
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x9b3b90u32, v); }
  if cpu.zf { pc = 0x4cfa75; continue; }
  pc = 0x4cfab5; continue;
 }
 0x4cfab5 => {
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4cfab7; continue;
 }
 0x4cfab7 => {
  { let v: u32 = cpu.esi.wrapping_sub(cpu.r32(0x8u32.wrapping_add(cpu.ebp))); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x9b3b90u32); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.sar32(cpu.esi, 1u32); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4cfad1); f_004cfba5(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if (cpu.sf != cpu.of) { pc = 0x4cfb1c; continue; }
  pc = 0x4cfad9; continue;
 }
 0x4cfad9 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), 0x0u32); }
  if cpu.zf { pc = 0x4cfb1c; continue; }
  pc = 0x4cfade; continue;
 }
 0x4cfade => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x4cfb14; continue; }
  pc = 0x4cfae2; continue;
 }
 0x4cfae2 => {
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.edi = v; }
  cpu.push(0x4cfaed); f_004c377e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4cfaee; continue;
 }
 0x4cfaee => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), 0x0u32); }
  if cpu.zf { pc = 0x4cfafe; continue; }
  pc = 0x4cfaf3; continue;
 }
 0x4cfaf3 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  pc = 0x4cfaee; continue;
 }
 0x4cfafe => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4cfb0c); f_004c4f20(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x4cfb4e; continue; }
  pc = 0x4cfb12; continue;
 }
 0x4cfb12 => {
  pc = 0x4cfb49; continue;
 }
 0x4cfb14 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.esi.wrapping_mul(4)), v); }
  pc = 0x4cfb4e; continue;
 }
 0x4cfb1c => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { pc = 0x4cfb9e; continue; }
  pc = 0x4cfb20; continue;
 }
 0x4cfb20 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.sf == cpu.of) { pc = 0x4cfb26; continue; }
  pc = 0x4cfb24; continue;
 }
 0x4cfb24 => {
  { let v: u32 = cpu.neg32(cpu.esi); cpu.esi = v; }
  pc = 0x4cfb26; continue;
 }
 0x4cfb26 => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.esi.wrapping_mul(4)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4cfb34); f_004c4f20(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x4cfa75; continue; }
  pc = 0x4cfb3e; continue;
 }
 0x4cfb3e => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))) & 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4)), v); }
  pc = 0x4cfb49; continue;
 }
 0x4cfb49 => {
  { let v: u32 = cpu.eax; cpu.w32(0x9b3b90u32, v); }
  pc = 0x4cfb4e; continue;
 }
 0x4cfb4e => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x4cfb9e; continue; }
  pc = 0x4cfb54; continue;
 }
 0x4cfb54 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4cfb5c); f_004d0049(cpu);
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4cfb66); f_004c3a16(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x4cfb9e; continue; }
  pc = 0x4cfb6e; continue;
 }
 0x4cfb6e => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4cfb77); f_004d0024(cpu);
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2))) & 0x0u16; cpu.w16(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.sbb32(cpu.ebx, cpu.ebx); cpu.ebx = v; }
  { let v: u32 = !cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.ebx & cpu.eax; cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x4d507cu32); cpu.push(0x4cfb97); cpu.call(t);
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4cfb9d); f_004c377e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4cfb9e; continue;
 }
 0x4cfb9e => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4cfa78; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cfba5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cfba5); }
 let mut pc: u32 = 0x4cfba5;
 loop { match pc {
 0x4cfba5 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x9b3b90u32); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4cfbe4; continue; }
  pc = 0x4cfbb3; continue;
 }
 0x4cfbb3 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  pc = 0x4cfbb7; continue;
 }
 0x4cfbb7 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x4cfbc2); f_004d00f7(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4cfbda; continue; }
  pc = 0x4cfbc9; continue;
 }
 0x4cfbc9 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edi.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), 0x3du16); }
  if cpu.zf { pc = 0x4cfbf4; continue; }
  pc = 0x4cfbd5; continue;
 }
 0x4cfbd5 => {
  { cpu.and16((cpu.eax as u16), (cpu.eax as u16)); }
  if cpu.zf { pc = 0x4cfbf4; continue; }
  pc = 0x4cfbda; continue;
 }
 0x4cfbda => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4cfbb7; continue; }
  pc = 0x4cfbe4; continue;
 }
 0x4cfbe4 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.r32(0x9b3b90u32)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 2u32); cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  pc = 0x4cfbf1; continue;
 }
 0x4cfbf1 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4cfbf4 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.r32(0x9b3b90u32)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 2u32); cpu.eax = v; }
  pc = 0x4cfbf1; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cfc01(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cfc01); }
 let mut pc: u32 = 0x4cfc01;
 loop { match pc {
 0x4cfc01 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x4cfc10; continue; }
  pc = 0x4cfc0c; continue;
 }
 0x4cfc0c => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4cfc10 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), 0x0u32); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.edi); cpu.eax = v; }
  if cpu.zf { pc = 0x4cfc22; continue; }
  pc = 0x4cfc18; continue;
 }
 0x4cfc18 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x4cfc18; continue; }
  pc = 0x4cfc22; continue;
 }
 0x4cfc22 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4cfc32); f_004c3a16(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = cpu.esi; cpu.ebp = v; }
  if !cpu.zf { pc = 0x4cfc43; continue; }
  pc = 0x4cfc3b; continue;
 }
 0x4cfc3b => {
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x4cfc42); f_004c4d7b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4cfc43; continue;
 }
 0x4cfc43 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ebx = v; }
  pc = 0x4cfc47; continue;
 }
 0x4cfc47 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4cfc5e; continue; }
  pc = 0x4cfc4b; continue;
 }
 0x4cfc4b => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ebx.wrapping_add(0x4u32); cpu.ebx = v; }
  cpu.push(0x4cfc54); f_004d01d8(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  pc = 0x4cfc47; continue;
 }
 0x4cfc5e => {
  { let v: u32 = cpu.and32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), 0x0u32); cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cfc68(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cfc68); }
 let mut pc: u32 = 0x4cfc68;
 loop { match pc {
 0x4cfc68 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.r32(0xd3e55cu32), 0x0u32); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.zf { pc = 0x4cfc8c; continue; }
  pc = 0x4cfc7a; continue;
 }
 0x4cfc7a => {
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4cfc85); f_004c3c10(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4cfdf8; continue;
 }
 0x4cfc8c => {
  { let v = 0x19u32; cpu.push(v); }
  cpu.push(0x4cfc93); f_004c5a9a(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x200u32; cpu.ebx = v; }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4cfcab; continue;
 }
 0x4cfcab => {
  { let v: u16 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)) as u16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u32 = (cpu.eax as u8) as u32; cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { cpu.and8(cpu.r8(0xd3e661u32.wrapping_add(cpu.edx)), 0x4u8); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x4cfd19; continue; }
  pc = 0x4cfcc2; continue;
 }
 0x4cfcc2 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), 0x0u8); }
  if !cpu.zf { pc = 0x4cfccb; continue; }
  pc = 0x4cfcc7; continue;
 }
 0x4cfcc7 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x4cfd36; continue;
 }
 0x4cfccb => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.r32(0xd3e54cu32); cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xd3e764u32); cpu.push(v); }
  cpu.push(0x4cfcea); f_004c7fa3(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x20u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x4cfcf9; continue; }
  pc = 0x4cfcf2; continue;
 }
 0x4cfcf2 => {
  { let v: u16 = cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)) as u16; cpu.edi = (cpu.edi & 0xffff0000) | v as u32; }
  pc = 0x4cfd11; continue;
 }
 0x4cfcf9 => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x4cfdcc; continue; }
  pc = 0x4cfd02; continue;
 }
 0x4cfd02 => {
  { let v: u16 = cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)) as u16; cpu.edi = (cpu.edi & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)) as u16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.shl32(cpu.edi, 8u32); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.eax); cpu.edi = v; }
  pc = 0x4cfd11; continue;
 }
 0x4cfd11 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x8u32.wrapping_add(cpu.ebp))); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4cfd36; continue;
 }
 0x4cfd19 => {
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  { let v: u8 = cpu.r8(0xd3e661u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8) & 0x10u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), 0x10u8); }
  if !cpu.zf { pc = 0x4cfd34; continue; }
  pc = 0x4cfd2a; continue;
 }
 0x4cfd2a => {
  { let v: u16 = cpu.r8(0xd3e560u32.wrapping_add(cpu.eax)) as u16; cpu.edi = (cpu.edi & 0xffff0000) | v as u32; }
  pc = 0x4cfd36; continue;
 }
 0x4cfd34 => {
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x4cfd36; continue;
 }
 0x4cfd36 => {
  { let v: u16 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) as u16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u32 = (cpu.eax as u8) as u32; cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { cpu.and8(cpu.r8(0xd3e661u32.wrapping_add(cpu.ecx)), 0x4u8); }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x4cfda0; continue; }
  pc = 0x4cfd4d; continue;
 }
 0x4cfd4d => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.esi)), 0x0u8); }
  if !cpu.zf { pc = 0x4cfd56; continue; }
  pc = 0x4cfd52; continue;
 }
 0x4cfd52 => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x4cfdb7; continue;
 }
 0x4cfd56 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.r32(0xd3e54cu32); cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xd3e764u32); cpu.push(v); }
  cpu.push(0x4cfd75); f_004c7fa3(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x20u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x4cfd84; continue; }
  pc = 0x4cfd7d; continue;
 }
 0x4cfd7d => {
  { let v: u16 = cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)) as u16; cpu.esi = (cpu.esi & 0xffff0000) | v as u32; }
  pc = 0x4cfd98; continue;
 }
 0x4cfd84 => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x4cfdcc; continue; }
  pc = 0x4cfd89; continue;
 }
 0x4cfd89 => {
  { let v: u16 = cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)) as u16; cpu.esi = (cpu.esi & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)) as u16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.shl32(cpu.esi, 8u32); cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  pc = 0x4cfd98; continue;
 }
 0x4cfd98 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4cfdb7; continue;
 }
 0x4cfda0 => {
  { let v: u32 = (cpu.eax as u16) as u32; cpu.esi = v; }
  { let v: u8 = cpu.r8(0xd3e661u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8) & 0x10u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0x10u8); }
  if !cpu.zf { pc = 0x4cfdb7; continue; }
  pc = 0x4cfdaf; continue;
 }
 0x4cfdaf => {
  { let v: u16 = cpu.r8(0xd3e560u32.wrapping_add(cpu.esi)) as u16; cpu.esi = (cpu.esi & 0xffff0000) | v as u32; }
  pc = 0x4cfdb7; continue;
 }
 0x4cfdb7 => {
  { cpu.sub16((cpu.edi as u16), (cpu.esi as u16)); }
  if !cpu.zf { pc = 0x4cfddb; continue; }
  pc = 0x4cfdbc; continue;
 }
 0x4cfdbc => {
  { cpu.and16((cpu.edi as u16), (cpu.edi as u16)); }
  if cpu.zf { pc = 0x4cfdee; continue; }
  pc = 0x4cfdc1; continue;
 }
 0x4cfdc1 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  pc = 0x4cfcab; continue;
 }
 0x4cfdcc => {
  { let v = 0x19u32; cpu.push(v); }
  cpu.push(0x4cfdd3); f_004c5afb(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = 0x7fffffffu32; cpu.eax = v; }
  pc = 0x4cfdf8; continue;
 }
 0x4cfddb => {
  { let v = 0x19u32; cpu.push(v); }
  cpu.push(0x4cfde2); f_004c5afb(cpu);
  { cpu.sub16((cpu.esi as u16), (cpu.edi as u16)); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  pc = 0x4cfdf8; continue;
 }
 0x4cfdee => {
  { let v = 0x19u32; cpu.push(v); }
  cpu.push(0x4cfdf5); f_004c5afb(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4cfdf8; continue;
 }
 0x4cfdf8 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cfdfd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cfdfd); }
 let mut pc: u32 = 0x4cfdfd;
 loop { match pc {
 0x4cfdfd => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { cpu.sub32(cpu.r32(0xd3e55cu32), cpu.esi); }
  if !cpu.zf { pc = 0x4cfe1a; continue; }
  pc = 0x4cfe0b; continue;
 }
 0x4cfe0b => {
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4cfe16); f_004c4870(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4cfe6c; continue;
 }
 0x4cfe1a => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x19u32; cpu.push(v); }
  cpu.push(0x4cfe22); f_004c5a9a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  pc = 0x4cfe26; continue;
 }
 0x4cfe26 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = (cpu.edx as u8) as u32; cpu.eax = v; }
  { let v: u32 = (cpu.eax as u8) as u32; cpu.edi = v; }
  { cpu.and8(cpu.r8(0xd3e661u32.wrapping_add(cpu.edi)), 0x4u8); }
  if cpu.zf { pc = 0x4cfe55; continue; }
  pc = 0x4cfe37; continue;
 }
 0x4cfe37 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x4cfe51; continue; }
  pc = 0x4cfe3f; continue;
 }
 0x4cfe3f => {
  { let v: u32 = (cpu.edx as u8) as u32; cpu.edi = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 8u32); cpu.eax = v; }
  { let v: u32 = cpu.eax | cpu.edi; cpu.eax = v; }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), cpu.eax); }
  if !cpu.zf { pc = 0x4cfe5c; continue; }
  pc = 0x4cfe4c; continue;
 }
 0x4cfe4c => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.ecx); cpu.esi = v; }
  pc = 0x4cfe5c; continue;
 }
 0x4cfe51 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  pc = 0x4cfe58; continue;
 }
 0x4cfe55 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), cpu.eax); }
  pc = 0x4cfe58; continue;
 }
 0x4cfe58 => {
  if !cpu.zf { pc = 0x4cfe5c; continue; }
  pc = 0x4cfe5a; continue;
 }
 0x4cfe5a => {
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  pc = 0x4cfe5c; continue;
 }
 0x4cfe5c => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if !cpu.zf { pc = 0x4cfe26; continue; }
  pc = 0x4cfe61; continue;
 }
 0x4cfe61 => {
  { let v = 0x19u32; cpu.push(v); }
  cpu.push(0x4cfe68); f_004c5afb(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x4cfe6c; continue;
 }
 0x4cfe6c => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cfe6f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cfe6f); }
 let mut pc: u32 = 0x4cfe6f;
 loop { match pc {
 0x4cfe6f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v = cpu.edi; cpu.push(v); }
  if cpu.zf { pc = 0x4cff03; continue; }
  pc = 0x4cfe7f; continue;
 }
 0x4cfe7f => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ebx)), 0x0u8); }
  if cpu.zf { pc = 0x4cff03; continue; }
  pc = 0x4cfe84; continue;
 }
 0x4cfe84 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x4cfeb0; continue; }
  pc = 0x4cfe8b; continue;
 }
 0x4cfe8b => {
  { let v = 0x104u32; cpu.push(v); }
  cpu.push(0x4cfe95); f_004c3a16(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x4cfea9; continue; }
  pc = 0x4cfe9c; continue;
 }
 0x4cfe9c => {
  cpu.push(0x4cfea1); f_004c3da3(cpu);
  { let v: u32 = 0xcu32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4cfefb; continue;
 }
 0x4cfea9 => {
  { let v: u32 = 0x104u32; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4cfeb0; continue;
 }
 0x4cfeb0 => {
  { let v: u32 = 0xcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x4d51a4u32); cpu.push(0x4cfebf); cpu.call(t);
  { cpu.sub32(cpu.eax, cpu.r32(0x10u32.wrapping_add(cpu.ebp))); }
  if cpu.cf { pc = 0x4cfede; continue; }
  pc = 0x4cfec4; continue;
 }
 0x4cfec4 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x4cfed1; continue; }
  pc = 0x4cfeca; continue;
 }
 0x4cfeca => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4cfed0); f_004c377e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4cfed1; continue;
 }
 0x4cfed1 => {
  cpu.push(0x4cfed6); f_004c3da3(cpu);
  { let v: u32 = 0x22u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4cfefb; continue;
 }
 0x4cfede => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4cfeff; continue; }
  pc = 0x4cfee2; continue;
 }
 0x4cfee2 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), cpu.eax); }
  if !cpu.zf { pc = 0x4cfeee; continue; }
  pc = 0x4cfee7; continue;
 }
 0x4cfee7 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4cfeed); f_004c377e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4cfeee; continue;
 }
 0x4cfeee => {
  let t = cpu.r32(0x4d50acu32); cpu.push(0x4cfef4); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4cfefa); f_004c3d30(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4cfefb; continue;
 }
 0x4cfefb => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4cff10; continue;
 }
 0x4cfeff => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x4cff10; continue;
 }
 0x4cff03 => {
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4cff0e); f_004c3e3b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4cff10; continue;
 }
 0x4cff10 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cff14(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cff14); }
 let mut pc: u32 = 0x4cff14;
 loop { match pc {
 0x4cff14 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0xffu32); }
  if (cpu.cf || cpu.zf) { pc = 0x4cff75; continue; }
  pc = 0x4cff24; continue;
 }
 0x4cff24 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0xbu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.shr32(cpu.eax, 8u32); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xau32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = (cpu.eax as u8) as u32; cpu.eax = v; }
  { cpu.and8(cpu.r8(0xd3e661u32.wrapping_add(cpu.eax)), 0x4u8); }
  if cpu.zf { pc = 0x4cff8a; continue; }
  pc = 0x4cff3b; continue;
 }
 0x4cff3b => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.r32(0xd3e54cu32); cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xau32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x100u32; cpu.push(v); }
  { let v = cpu.r32(0xd3e764u32); cpu.push(v); }
  cpu.push(0x4cff5f); f_004c7fa3(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x20u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4cff8a; continue; }
  pc = 0x4cff66; continue;
 }
 0x4cff66 => {
  { let v: u32 = cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)) as u32; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 8u32); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.ecx); cpu.eax = v; }
  pc = 0x4cff8c; continue;
 }
 0x4cff75 => {
  { let v: u8 = cpu.r8(0xd3e661u32.wrapping_add(cpu.ebx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8) & 0x10u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0x10u8); }
  if !cpu.zf { pc = 0x4cff8a; continue; }
  pc = 0x4cff81; continue;
 }
 0x4cff81 => {
  { let v: u32 = cpu.r8(0xd3e560u32.wrapping_add(cpu.ebx)) as u32; cpu.eax = v; }
  pc = 0x4cff8c; continue;
 }
 0x4cff8a => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  pc = 0x4cff8c; continue;
 }
 0x4cff8c => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cff8f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cff8f); }
 let mut pc: u32 = 0x4cff8f;
 loop { match pc {
 0x4cff8f => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0xd3e55cu32), cpu.ebx); }
  if !cpu.zf { pc = 0x4cffab; continue; }
  pc = 0x4cff9a; continue;
 }
 0x4cff9a => {
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x4cffa7); f_004cc950(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4cffab => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x19u32; cpu.push(v); }
  cpu.push(0x4cffb3); f_004c5a9a(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.esi)), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x4d0011; continue; }
  pc = 0x4cffbc; continue;
 }
 0x4cffbc => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  pc = 0x4cffc1; continue;
 }
 0x4cffc1 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), (cpu.ebx as u8)); }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  if cpu.zf { pc = 0x4cfff6; continue; }
  pc = 0x4cffc7; continue;
 }
 0x4cffc7 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = (cpu.ecx as u8) as u32; cpu.edx = v; }
  { cpu.and8(cpu.r8(0xd3e661u32.wrapping_add(cpu.edx)), 0x4u8); }
  if cpu.zf { pc = 0x4cffed; continue; }
  pc = 0x4cffd5; continue;
 }
 0x4cffd5 => {
  { cpu.sub8((cpu.ecx as u8), cpu.r8(0x0u32.wrapping_add(cpu.esi))); }
  if !cpu.zf { pc = 0x4cffe1; continue; }
  pc = 0x4cffd9; continue;
 }
 0x4cffd9 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), cpu.r8(0x1u32.wrapping_add(cpu.esi))); }
  if cpu.zf { pc = 0x4cfff6; continue; }
  pc = 0x4cffe1; continue;
 }
 0x4cffe1 => {
  { cpu.sub8(cpu.r8(0x1u32.wrapping_add(cpu.eax)), (cpu.ebx as u8)); }
  { let v: u32 = 0x1u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  if cpu.zf { pc = 0x4cfff6; continue; }
  pc = 0x4cffe9; continue;
 }
 0x4cffe9 => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  pc = 0x4cfff1; continue;
 }
 0x4cffed => {
  { cpu.sub8((cpu.ecx as u8), cpu.r8(0x0u32.wrapping_add(cpu.esi))); }
  if cpu.zf { pc = 0x4cfff6; continue; }
  pc = 0x4cfff1; continue;
 }
 0x4cfff1 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x4cffc7; continue; }
  pc = 0x4cfff6; continue;
 }
 0x4cfff6 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x4d0010; continue; }
  pc = 0x4cfffa; continue;
 }
 0x4cfffa => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) as u32; cpu.eax = v; }
  { cpu.and8(cpu.r8(0xd3e661u32.wrapping_add(cpu.eax)), 0x4u8); }
  if cpu.zf { pc = 0x4d000b; continue; }
  pc = 0x4d0006; continue;
 }
 0x4d0006 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.esi)), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x4d0010; continue; }
  pc = 0x4d000b; continue;
 }
 0x4d000b => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.esi)), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x4cffc1; continue; }
  pc = 0x4d0010; continue;
 }
 0x4d0010 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x4d0011; continue;
 }
 0x4d0011 => {
  { let v = 0x19u32; cpu.push(v); }
  cpu.push(0x4d0018); f_004c5afb(cpu);
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u8 = cpu.neg8((cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0024(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0024); }
 let mut pc: u32 = 0x4d0024;
 loop { match pc {
 0x4d0024 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u32 = 0x2u32.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4d0036; continue;
 }
 0x4d0036 => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.and16((cpu.edx as u16), (cpu.edx as u16)); }
  if cpu.zf { pc = 0x4d0047; continue; }
  pc = 0x4d003d; continue;
 }
 0x4d003d => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x4d0036; continue;
 }
 0x4d0047 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0049(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0049); }
 let mut pc: u32 = 0x4d0049;
 loop { match pc {
 0x4d0049 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.ecx)), 0x0u16); }
  { let v: u32 = 0x2u32.wrapping_add(cpu.ecx); cpu.eax = v; }
  if cpu.zf { pc = 0x4d0060; continue; }
  pc = 0x4d0056; continue;
 }
 0x4d0056 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.and16((cpu.edx as u16), (cpu.edx as u16)); }
  if !cpu.zf { pc = 0x4d0056; continue; }
  pc = 0x4d0060; continue;
 }
 0x4d0060 => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0066(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0066); }
 let mut pc: u32 = 0x4d0066;
 loop { match pc {
 0x4d0066 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x9b3b88u32); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4d00c2; continue; }
  pc = 0x4d0076; continue;
 }
 0x4d0076 => {
  { let v: u32 = cpu.r32(0x4d5130u32); cpu.ebx = v; }
  pc = 0x4d007c; continue;
 }
 0x4d007c => {
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x4d0088); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebp); }
  if cpu.zf { pc = 0x4d00c9; continue; }
  pc = 0x4d008e; continue;
 }
 0x4d008e => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(1)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d0097); f_004c3a16(cpu);
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.ebp, cpu.ebp); }
  if cpu.zf { pc = 0x4d00c9; continue; }
  pc = 0x4d009e; continue;
 }
 0x4d009e => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x4d00aa); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4d00c9; continue; }
  pc = 0x4d00ae; continue;
 }
 0x4d00ae => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x4d00b6); f_004cfa12(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4d007c; continue; }
  pc = 0x4d00c2; continue;
 }
 0x4d00c2 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4d00c4; continue;
 }
 0x4d00c4 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d00c9 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x4d00c4; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d00ce(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d00ce); }
 let mut pc: u32 = 0x4d00ce;
 loop { match pc {
 0x4d00ce => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  pc = 0x4d00d2; continue;
 }
 0x4d00d2 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.and16((cpu.ecx as u16), (cpu.ecx as u16)); }
  if cpu.zf { pc = 0x4d00e5; continue; }
  pc = 0x4d00da; continue;
 }
 0x4d00da => {
  { cpu.sub16((cpu.ecx as u16), cpu.r16(0x8u32.wrapping_add(cpu.esp))); }
  if cpu.zf { pc = 0x4d00e5; continue; }
  pc = 0x4d00e1; continue;
 }
 0x4d00e1 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x4d00d2; continue;
 }
 0x4d00e5 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.ecx as u16).wrapping_sub(cpu.r16(0x8u32.wrapping_add(cpu.esp))); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.neg16((cpu.ecx as u16)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.sbb32(cpu.ecx, cpu.ecx); cpu.ecx = v; }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.eax, cpu.ecx); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d00f7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d00f7); }
 let mut pc: u32 = 0x4d00f7;
 loop { match pc {
 0x4d00f7 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), cpu.ebx); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.zf { pc = 0x4d010c; continue; }
  pc = 0x4d0105; continue;
 }
 0x4d0105 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4d01d3; continue;
 }
 0x4d010c => {
  { cpu.sub32(cpu.r32(0x9b3c2cu32), cpu.ebx); }
  if cpu.zf { pc = 0x4d0160; continue; }
  pc = 0x4d0114; continue;
 }
 0x4d0114 => {
  { let v: u32 = 0xd3f8c8u32; cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x4d51d0u32); cpu.push(0x4d0120); cpu.call(t);
  { cpu.sub32(cpu.r32(0xd3f8c4u32), cpu.ebx); }
  { let v: u32 = cpu.r32(0x4d51ccu32); cpu.edi = v; }
  if cpu.zf { pc = 0x4d0142; continue; }
  pc = 0x4d012e; continue;
 }
 0x4d012e => {
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4d0131); cpu.call(t);
  { let v = 0x13u32; cpu.push(v); }
  cpu.push(0x4d0138); f_004c5a9a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4d0145; continue;
 }
 0x4d0142 => {
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4d0145; continue;
 }
 0x4d0145 => {
  { let v: u32 = cpu.r32(0x9b3c2cu32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if !cpu.zf { pc = 0x4d0173; continue; }
  pc = 0x4d014e; continue;
 }
 0x4d014e => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if cpu.zf { pc = 0x4d015d; continue; }
  pc = 0x4d0153; continue;
 }
 0x4d0153 => {
  { let v = 0x13u32; cpu.push(v); }
  cpu.push(0x4d015a); f_004c5afb(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4d0160; continue;
 }
 0x4d015d => {
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4d0160); cpu.call(t);
  pc = 0x4d0160; continue;
 }
 0x4d0160 => {
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4d016e); f_004d0451(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x4d01d3; continue;
 }
 0x4d0173 => {
  { let v = cpu.r32(0x9b3c44u32); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x1001u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d0190); f_004d0206(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { pc = 0x4d01bd; continue; }
  pc = 0x4d0199; continue;
 }
 0x4d0199 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), cpu.eax); }
  if cpu.zf { pc = 0x4d01a8; continue; }
  pc = 0x4d019e; continue;
 }
 0x4d019e => {
  { let v = 0x13u32; cpu.push(v); }
  cpu.push(0x4d01a5); f_004c5afb(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4d01ab; continue;
 }
 0x4d01a8 => {
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4d01ab); cpu.call(t);
  pc = 0x4d01ab; continue;
 }
 0x4d01ab => {
  cpu.push(0x4d01b0); f_004c3da3(cpu);
  { let v: u32 = 0x16u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x7fffffffu32; cpu.eax = v; }
  pc = 0x4d01d3; continue;
 }
 0x4d01bd => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x4d01cd; continue; }
  pc = 0x4d01c3; continue;
 }
 0x4d01c3 => {
  { let v = 0x13u32; cpu.push(v); }
  cpu.push(0x4d01ca); f_004c5afb(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4d01d0; continue;
 }
 0x4d01cd => {
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4d01d0); cpu.call(t);
  pc = 0x4d01d0; continue;
 }
 0x4d01d0 => {
  { let v: u32 = 0xfffffffeu32.wrapping_add(cpu.ebx); cpu.eax = v; }
  pc = 0x4d01d3; continue;
 }
 0x4d01d3 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d01d8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d01d8); }
 let mut pc: u32 = 0x4d01d8;
 loop { match pc {
 0x4d01d8 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x4d0202; continue; }
  pc = 0x4d01e1; continue;
 }
 0x4d01e1 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4d01e7); f_004d0049(cpu);
  { let v: u32 = 0x2u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d01f1); f_004c3a16(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x4d0202; continue; }
  pc = 0x4d01f7; continue;
 }
 0x4d01f7 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d01fe); f_004d0024(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d0202 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0206(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0206); }
 let mut pc: u32 = 0x4d0206;
 loop { match pc {
 0x4d0206 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d73c8u32; cpu.push(v); }
  { let v = 0x4c69c4u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.r32(0x9b3f00u32), cpu.edi); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  if !cpu.zf { pc = 0x4d0254; continue; }
  pc = 0x4d0239; continue;
 }
 0x4d0239 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x4d6b00u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x4d50d8u32); cpu.push(0x4d024a); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4d02b5; continue; }
  pc = 0x4d024e; continue;
 }
 0x4d024e => {
  { let v: u32 = cpu.esi; cpu.w32(0x9b3f00u32, v); }
  pc = 0x4d0254; continue;
 }
 0x4d0254 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4d026b; continue; }
  pc = 0x4d025b; continue;
 }
 0x4d025b => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4d0264); f_004d0421(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4d026b; continue;
 }
 0x4d026b => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.ebp)), cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4d0280; continue; }
  pc = 0x4d0270; continue;
 }
 0x4d0270 => {
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4d027b); f_004d0421(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4d0280; continue;
 }
 0x4d0280 => {
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if cpu.zf { pc = 0x4d03f3; continue; }
  pc = 0x4d0288; continue;
 }
 0x4d0288 => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.ebp)), cpu.edi); }
  if cpu.zf { pc = 0x4d03f3; continue; }
  pc = 0x4d0291; continue;
 }
 0x4d0291 => {
  { let v: u32 = cpu.r32(0x9b3f00u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if !cpu.zf { pc = 0x4d02e0; continue; }
  pc = 0x4d029a; continue;
 }
 0x4d029a => {
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4d50d8u32); cpu.push(0x4d02b0); cpu.call(t);
  pc = 0x4d040f; continue;
 }
 0x4d02b5 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x4d6afcu32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x4d5058u32); cpu.push(0x4d02c6); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4d02d9; continue; }
  pc = 0x4d02ca; continue;
 }
 0x4d02ca => {
  { let v: u32 = 0x2u32; cpu.w32(0x9b3f00u32, v); }
  pc = 0x4d0254; continue;
 }
 0x4d02d9 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4d040f; continue;
 }
 0x4d02e0 => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x4d02d9; continue; }
  pc = 0x4d02e5; continue;
 }
 0x4d02e5 => {
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.ebp)), cpu.edi); }
  if !cpu.zf { pc = 0x4d02f2; continue; }
  pc = 0x4d02ea; continue;
 }
 0x4d02ea => {
  { let v: u32 = cpu.r32(0x9b3c40u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4d02f2; continue;
 }
 0x4d02f2 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = 0x220u32; cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4d5128u32); cpu.push(0x4d0309); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x4d02d9; continue; }
  pc = 0x4d0310; continue;
 }
 0x4d0310 => {
  { let v: u32 = cpu.edi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax.wrapping_add(0x3u32); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) & 0xfcu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.push(0x4d031d); f_004c2920(cpu);
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4d0340; continue;
 }
 0x4d0340 => {
  { cpu.sub32(cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)), cpu.edi); }
  if cpu.zf { pc = 0x4d02d9; continue; }
  pc = 0x4d0345; continue;
 }
 0x4d0345 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.r32(0x4d5128u32); cpu.ebx = v; }
  let t = cpu.ebx; cpu.push(0x4d035f); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4d02d9; continue; }
  pc = 0x4d0367; continue;
 }
 0x4d0367 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x4d0377); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x4d02d9; continue; }
  pc = 0x4d0382; continue;
 }
 0x4d0382 => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax.wrapping_add(0x3u32); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) & 0xfcu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.push(0x4d0393); f_004c2920(cpu);
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4d03b5; continue;
 }
 0x4d03b5 => {
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if cpu.zf { pc = 0x4d02d9; continue; }
  pc = 0x4d03bd; continue;
 }
 0x4d03bd => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4d5128u32); cpu.push(0x4d03d3); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4d02d9; continue; }
  pc = 0x4d03db; continue;
 }
 0x4d03db => {
  { let v = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4d5058u32); cpu.push(0x4d03f1); cpu.call(t);
  pc = 0x4d040f; continue;
 }
 0x4d03f3 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.r32(0x1cu32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  if !cpu.zf { pc = 0x4d03ff; continue; }
  pc = 0x4d03fa; continue;
 }
 0x4d03fa => {
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x4d040f; continue;
 }
 0x4d03ff => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u8 = ((cpu.sf == cpu.of)) as u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0xfffffffeu32; cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  pc = 0x4d040f; continue;
 }
 0x4d040f => {
  { let v: u32 = 0xffffffccu32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d032b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d032b); }
 let mut pc: u32 = 0x4d032b;
 loop { match pc {
 0x4d032b => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d032f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d032f); }
 let mut pc: u32 = 0x4d032f;
 loop { match pc {
 0x4d02d9 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4d040f; continue;
 }
 0x4d032f => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esp = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x220u32; cpu.esi = v; }
  { cpu.sub32(cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)), cpu.edi); }
  if cpu.zf { pc = 0x4d02d9; continue; }
  pc = 0x4d0345; continue;
 }
 0x4d0345 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.r32(0x4d5128u32); cpu.ebx = v; }
  let t = cpu.ebx; cpu.push(0x4d035f); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4d02d9; continue; }
  pc = 0x4d0367; continue;
 }
 0x4d0367 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x4d0377); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x4d02d9; continue; }
  pc = 0x4d0382; continue;
 }
 0x4d0382 => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax.wrapping_add(0x3u32); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) & 0xfcu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.push(0x4d0393); f_004c2920(cpu);
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4d03b5; continue;
 }
 0x4d03b5 => {
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if cpu.zf { pc = 0x4d02d9; continue; }
  pc = 0x4d03bd; continue;
 }
 0x4d03bd => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4d5128u32); cpu.push(0x4d03d3); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4d02d9; continue; }
  pc = 0x4d03db; continue;
 }
 0x4d03db => {
  { let v = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4d5058u32); cpu.push(0x4d03f1); cpu.call(t);
  pc = 0x4d040f; continue;
 }
 0x4d040f => {
  { let v: u32 = 0xffffffccu32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d03a1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d03a1); }
 let mut pc: u32 = 0x4d03a1;
 loop { match pc {
 0x4d03a1 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d03a5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d03a5); }
 let mut pc: u32 = 0x4d03a5;
 loop { match pc {
 0x4d02d9 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4d040f; continue;
 }
 0x4d03a5 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esp = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x220u32; cpu.esi = v; }
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if cpu.zf { pc = 0x4d02d9; continue; }
  pc = 0x4d03bd; continue;
 }
 0x4d03bd => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4d5128u32); cpu.push(0x4d03d3); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4d02d9; continue; }
  pc = 0x4d03db; continue;
 }
 0x4d03db => {
  { let v = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4d5058u32); cpu.push(0x4d03f1); cpu.call(t);
  pc = 0x4d040f; continue;
 }
 0x4d040f => {
  { let v: u32 = 0xffffffccu32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0421(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0421); }
 let mut pc: u32 = 0x4d0421;
 loop { match pc {
 0x4d0421 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.edx); cpu.ecx = v; }
  if cpu.zf { pc = 0x4d0440; continue; }
  pc = 0x4d0431; continue;
 }
 0x4d0431 => {
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.eax)), 0x0u16); }
  if cpu.zf { pc = 0x4d0440; continue; }
  pc = 0x4d0437; continue;
 }
 0x4d0437 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x4d0431; continue; }
  pc = 0x4d0440; continue;
 }
 0x4d0440 => {
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.eax)), 0x0u16); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  if !cpu.zf { pc = 0x4d044e; continue; }
  pc = 0x4d0447; continue;
 }
 0x4d0447 => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.r32(0x4u32.wrapping_add(cpu.esp))); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 1u32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d044e => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0451(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0451); }
 let mut pc: u32 = 0x4d0451;
 loop { match pc {
 0x4d0451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), cpu.esi); }
  if cpu.zf { pc = 0x4d0546; continue; }
  pc = 0x4d0463; continue;
 }
 0x4d0463 => {
  { cpu.sub32(cpu.r32(0x9b3c30u32), cpu.esi); }
  { let v = cpu.ebx; cpu.push(v); }
  if !cpu.zf { pc = 0x4d04bd; continue; }
  pc = 0x4d046c; continue;
 }
 0x4d046c => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  pc = 0x4d0472; continue;
 }
 0x4d0472 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), 0x5au16); }
  if (!cpu.cf && !cpu.zf) { pc = 0x4d0484; continue; }
  pc = 0x4d047b; continue;
 }
 0x4d047b => {
  { cpu.sub16((cpu.eax as u16), 0x41u16); }
  if cpu.cf { pc = 0x4d0484; continue; }
  pc = 0x4d0481; continue;
 }
 0x4d0481 => {
  { let v: u32 = cpu.eax.wrapping_add(0x20u32); cpu.eax = v; }
  pc = 0x4d0484; continue;
 }
 0x4d0484 => {
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.edx)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), 0x5au16); }
  if (!cpu.cf && !cpu.zf) { pc = 0x4d0499; continue; }
  pc = 0x4d0490; continue;
 }
 0x4d0490 => {
  { cpu.sub16((cpu.eax as u16), 0x41u16); }
  if cpu.cf { pc = 0x4d0499; continue; }
  pc = 0x4d0496; continue;
 }
 0x4d0496 => {
  { let v: u32 = cpu.eax.wrapping_add(0x20u32); cpu.eax = v; }
  pc = 0x4d0499; continue;
 }
 0x4d0499 => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x4d053b; continue; }
  pc = 0x4d04a9; continue;
 }
 0x4d04a9 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub16((cpu.eax as u16), (cpu.esi as u16)); }
  if cpu.zf { pc = 0x4d053b; continue; }
  pc = 0x4d04b5; continue;
 }
 0x4d04b5 => {
  { cpu.sub16((cpu.eax as u16), cpu.r16(0x8u32.wrapping_add(cpu.ebp))); }
  if cpu.zf { pc = 0x4d0472; continue; }
  pc = 0x4d04bb; continue;
 }
 0x4d04bb => {
  pc = 0x4d053b; continue;
 }
 0x4d04bd => {
  { let v: u32 = 0xd3f8c8u32; cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x4d51d0u32); cpu.push(0x4d04c9); cpu.call(t);
  { cpu.sub32(cpu.r32(0xd3f8c4u32), cpu.esi); }
  if cpu.zf { pc = 0x4d04e9; continue; }
  pc = 0x4d04d1; continue;
 }
 0x4d04d1 => {
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x4d51ccu32); cpu.push(0x4d04d8); cpu.call(t);
  { let v = 0x13u32; cpu.push(v); }
  cpu.push(0x4d04df); f_004c5a9a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4d04ec; continue;
 }
 0x4d04e9 => {
  { let v: u32 = cpu.esi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4d04ec; continue;
 }
 0x4d04ec => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  pc = 0x4d04f3; continue;
 }
 0x4d04f3 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  cpu.push(0x4d04fe); f_004d0549(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.edi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  cpu.push(0x4d050c); f_004d0549(cpu);
  { let v: u32 = cpu.dec32(cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x4d0523; continue; }
  pc = 0x4d0516; continue;
 }
 0x4d0516 => {
  { cpu.sub16(cpu.r16(0xcu32.wrapping_add(cpu.ebp)), 0x0u16); }
  if cpu.zf { pc = 0x4d0523; continue; }
  pc = 0x4d051d; continue;
 }
 0x4d051d => {
  { cpu.sub16(cpu.r16(0xcu32.wrapping_add(cpu.ebp)), (cpu.eax as u16)); }
  if cpu.zf { pc = 0x4d04f3; continue; }
  pc = 0x4d0523; continue;
 }
 0x4d0523 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  if cpu.zf { pc = 0x4d0534; continue; }
  pc = 0x4d052a; continue;
 }
 0x4d052a => {
  { let v = 0x13u32; cpu.push(v); }
  cpu.push(0x4d0531); f_004c5afb(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4d053b; continue;
 }
 0x4d0534 => {
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x4d51ccu32); cpu.push(0x4d053b); cpu.call(t);
  pc = 0x4d053b; continue;
 }
 0x4d053b => {
  { let v: u32 = cpu.r16(0x8u32.wrapping_add(cpu.ebp)) as u32; cpu.ecx = v; }
  { let v: u32 = cpu.r16(0xcu32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x4d0546; continue;
 }
 0x4d0546 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0549(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0549); }
 let mut pc: u32 = 0x4d0549;
 loop { match pc {
 0x4d0549 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub16((cpu.eax as u16), 0xffffu16); }
  if !cpu.zf { pc = 0x4d055b; continue; }
  pc = 0x4d0556; continue;
 }
 0x4d0556 => {
  { let v: u16 = cpu.or16((cpu.eax as u16), (cpu.eax as u16)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d055b => {
  { cpu.sub32(cpu.r32(0x9b3c30u32), 0x0u32); }
  if !cpu.zf { pc = 0x4d0575; continue; }
  pc = 0x4d0564; continue;
 }
 0x4d0564 => {
  { cpu.sub16((cpu.eax as u16), 0x41u16); }
  if cpu.cf { pc = 0x4d05bc; continue; }
  pc = 0x4d056a; continue;
 }
 0x4d056a => {
  { cpu.sub16((cpu.eax as u16), 0x5au16); }
  if (!cpu.cf && !cpu.zf) { pc = 0x4d05bc; continue; }
  pc = 0x4d0570; continue;
 }
 0x4d0570 => {
  { let v: u32 = cpu.add32(cpu.eax, 0x20u32); cpu.eax = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d0575 => {
  { cpu.sub16((cpu.eax as u16), 0x100u16); }
  if !cpu.cf { pc = 0x4d058f; continue; }
  pc = 0x4d057b; continue;
 }
 0x4d057b => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d0583); f_004d07c7(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4d058f; continue; }
  pc = 0x4d0589; continue;
 }
 0x4d0589 => {
  { let v: u16 = cpu.r16(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d058f => {
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0xfffffffeu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x100u32; cpu.push(v); }
  { let v = cpu.r32(0x9b3c30u32); cpu.push(v); }
  cpu.push(0x4d05ad); f_004d05be(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u16 = cpu.r16(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  if cpu.zf { pc = 0x4d05bc; continue; }
  pc = 0x4d05b8; continue;
 }
 0x4d05b8 => {
  { let v: u16 = cpu.r16(0xfffffffeu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  pc = 0x4d05bc; continue;
 }
 0x4d05bc => {
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d05be(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d05be); }
 let mut pc: u32 = 0x4d05be;
 loop { match pc {
 0x4d05be => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d73e0u32; cpu.push(v); }
  { let v = 0x4c69c4u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x1cu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x9b3f04u32), cpu.esi); }
  if !cpu.zf { pc = 0x4d0634; continue; }
  pc = 0x4d05ee; continue;
 }
 0x4d05ee => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x4d6b00u32; cpu.push(v); }
  { let v: u32 = 0x100u32; cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x4d511cu32); cpu.push(0x4d0606); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4d0612; continue; }
  pc = 0x4d060a; continue;
 }
 0x4d060a => {
  { let v: u32 = cpu.ebx; cpu.w32(0x9b3f04u32, v); }
  pc = 0x4d0634; continue;
 }
 0x4d0612 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x4d6afcu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x4d5120u32); cpu.push(0x4d0622); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4d07b3; continue; }
  pc = 0x4d062a; continue;
 }
 0x4d062a => {
  { let v: u32 = 0x2u32; cpu.w32(0x9b3f04u32, v); }
  pc = 0x4d0634; continue;
 }
 0x4d0634 => {
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.ebp)), cpu.esi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4d0649; continue; }
  pc = 0x4d0639; continue;
 }
 0x4d0639 => {
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4d0644); f_004d0421(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4d0649; continue;
 }
 0x4d0649 => {
  { let v: u32 = cpu.r32(0x9b3f04u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x4d0670; continue; }
  pc = 0x4d0653; continue;
 }
 0x4d0653 => {
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4d511cu32); cpu.push(0x4d066b); cpu.call(t);
  pc = 0x4d07b5; continue;
 }
 0x4d0670 => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x4d07b3; continue; }
  pc = 0x4d0679; continue;
 }
 0x4d0679 => {
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.ebp)), cpu.esi); }
  if !cpu.zf { pc = 0x4d0686; continue; }
  pc = 0x4d067e; continue;
 }
 0x4d067e => {
  { let v: u32 = cpu.r32(0x9b3c40u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4d0686; continue;
 }
 0x4d0686 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x220u32; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4d5128u32); cpu.push(0x4d069e); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x4d07b3; continue; }
  pc = 0x4d06a9; continue;
 }
 0x4d06a9 => {
  { let v: u32 = cpu.esi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax.wrapping_add(0x3u32); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) & 0xfcu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.push(0x4d06b6); f_004c2920(cpu);
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4d06cc; continue;
 }
 0x4d06cc => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)), cpu.esi); }
  if cpu.zf { pc = 0x4d07b3; continue; }
  pc = 0x4d06d9; continue;
 }
 0x4d06d9 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x220u32; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4d5128u32); cpu.push(0x4d06f5); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4d07b3; continue; }
  pc = 0x4d06fd; continue;
 }
 0x4d06fd => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4d5120u32); cpu.push(0x4d0711); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.edi, cpu.esi); }
  if cpu.zf { pc = 0x4d07b3; continue; }
  pc = 0x4d071e; continue;
 }
 0x4d071e => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax.wrapping_add(0x3u32); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) & 0xfcu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.push(0x4d072f); f_004c2920(cpu);
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4d074f; continue;
 }
 0x4d074f => {
  { cpu.sub32(cpu.ebx, cpu.esi); }
  if cpu.zf { pc = 0x4d07b3; continue; }
  pc = 0x4d0753; continue;
 }
 0x4d0753 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4d5120u32); cpu.push(0x4d0767); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4d07b3; continue; }
  pc = 0x4d076b; continue;
 }
 0x4d076b => {
  { cpu.and8(cpu.r8(0xdu32.wrapping_add(cpu.ebp)), 0x4u8); }
  if cpu.zf { pc = 0x4d078d; continue; }
  pc = 0x4d0771; continue;
 }
 0x4d0771 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x4d07af; continue; }
  pc = 0x4d0778; continue;
 }
 0x4d0778 => {
  { cpu.sub32(cpu.eax, cpu.edi); }
  if (cpu.sf != cpu.of) { pc = 0x4d077e; continue; }
  pc = 0x4d077c; continue;
 }
 0x4d077c => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x4d077e; continue;
 }
 0x4d077e => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4d0788); f_004c2670(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x4d07af; continue;
 }
 0x4d078d => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.ebp)), cpu.esi); }
  if !cpu.zf { pc = 0x4d0796; continue; }
  pc = 0x4d0792; continue;
 }
 0x4d0792 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  pc = 0x4d079c; continue;
 }
 0x4d0796 => {
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  pc = 0x4d079c; continue;
 }
 0x4d079c => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4d5130u32); cpu.push(0x4d07a9); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.esi); }
  if cpu.zf { pc = 0x4d07b3; continue; }
  pc = 0x4d07af; continue;
 }
 0x4d07af => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x4d07b5; continue;
 }
 0x4d07b3 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4d07b5; continue;
 }
 0x4d07b5 => {
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d06c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d06c0); }
 let mut pc: u32 = 0x4d06c0;
 loop { match pc {
 0x4d06c0 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d06c4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d06c4); }
 let mut pc: u32 = 0x4d06c4;
 loop { match pc {
 0x4d06c4 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esp = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)), cpu.esi); }
  if cpu.zf { pc = 0x4d07b3; continue; }
  pc = 0x4d06d9; continue;
 }
 0x4d06d9 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x220u32; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4d5128u32); cpu.push(0x4d06f5); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4d07b3; continue; }
  pc = 0x4d06fd; continue;
 }
 0x4d06fd => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4d5120u32); cpu.push(0x4d0711); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.edi, cpu.esi); }
  if cpu.zf { pc = 0x4d07b3; continue; }
  pc = 0x4d071e; continue;
 }
 0x4d071e => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax.wrapping_add(0x3u32); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) & 0xfcu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.push(0x4d072f); f_004c2920(cpu);
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4d074f; continue;
 }
 0x4d074f => {
  { cpu.sub32(cpu.ebx, cpu.esi); }
  if cpu.zf { pc = 0x4d07b3; continue; }
  pc = 0x4d0753; continue;
 }
 0x4d0753 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4d5120u32); cpu.push(0x4d0767); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4d07b3; continue; }
  pc = 0x4d076b; continue;
 }
 0x4d076b => {
  { cpu.and8(cpu.r8(0xdu32.wrapping_add(cpu.ebp)), 0x4u8); }
  if cpu.zf { pc = 0x4d078d; continue; }
  pc = 0x4d0771; continue;
 }
 0x4d0771 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x4d07af; continue; }
  pc = 0x4d0778; continue;
 }
 0x4d0778 => {
  { cpu.sub32(cpu.eax, cpu.edi); }
  if (cpu.sf != cpu.of) { pc = 0x4d077e; continue; }
  pc = 0x4d077c; continue;
 }
 0x4d077c => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x4d077e; continue;
 }
 0x4d077e => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4d0788); f_004c2670(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x4d07af; continue;
 }
 0x4d078d => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.ebp)), cpu.esi); }
  if !cpu.zf { pc = 0x4d0796; continue; }
  pc = 0x4d0792; continue;
 }
 0x4d0792 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  pc = 0x4d079c; continue;
 }
 0x4d0796 => {
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  pc = 0x4d079c; continue;
 }
 0x4d079c => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4d5130u32); cpu.push(0x4d07a9); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.esi); }
  if cpu.zf { pc = 0x4d07b3; continue; }
  pc = 0x4d07af; continue;
 }
 0x4d07af => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x4d07b5; continue;
 }
 0x4d07b3 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4d07b5; continue;
 }
 0x4d07b5 => {
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d073d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d073d); }
 let mut pc: u32 = 0x4d073d;
 loop { match pc {
 0x4d073d => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0741(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0741); }
 let mut pc: u32 = 0x4d0741;
 loop { match pc {
 0x4d0741 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esp = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { cpu.sub32(cpu.ebx, cpu.esi); }
  if cpu.zf { pc = 0x4d07b3; continue; }
  pc = 0x4d0753; continue;
 }
 0x4d0753 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4d5120u32); cpu.push(0x4d0767); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4d07b3; continue; }
  pc = 0x4d076b; continue;
 }
 0x4d076b => {
  { cpu.and8(cpu.r8(0xdu32.wrapping_add(cpu.ebp)), 0x4u8); }
  if cpu.zf { pc = 0x4d078d; continue; }
  pc = 0x4d0771; continue;
 }
 0x4d0771 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x4d07af; continue; }
  pc = 0x4d0778; continue;
 }
 0x4d0778 => {
  { cpu.sub32(cpu.eax, cpu.edi); }
  if (cpu.sf != cpu.of) { pc = 0x4d077e; continue; }
  pc = 0x4d077c; continue;
 }
 0x4d077c => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x4d077e; continue;
 }
 0x4d077e => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4d0788); f_004c2670(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x4d07af; continue;
 }
 0x4d078d => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.ebp)), cpu.esi); }
  if !cpu.zf { pc = 0x4d0796; continue; }
  pc = 0x4d0792; continue;
 }
 0x4d0792 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  pc = 0x4d079c; continue;
 }
 0x4d0796 => {
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  pc = 0x4d079c; continue;
 }
 0x4d079c => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4d5130u32); cpu.push(0x4d07a9); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.esi); }
  if cpu.zf { pc = 0x4d07b3; continue; }
  pc = 0x4d07af; continue;
 }
 0x4d07af => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x4d07b5; continue;
 }
 0x4d07b3 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4d07b5; continue;
 }
 0x4d07b5 => {
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d07c7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d07c7); }
 let mut pc: u32 = 0x4d07c7;
 loop { match pc {
 0x4d07c7 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { cpu.sub16(cpu.r16(0x8u32.wrapping_add(cpu.ebp)), 0xffffu16); }
  if cpu.zf { pc = 0x4d0807; continue; }
  pc = 0x4d07d3; continue;
 }
 0x4d07d3 => {
  { cpu.sub16(cpu.r16(0x8u32.wrapping_add(cpu.ebp)), 0x100u16); }
  if !cpu.cf { pc = 0x4d07eb; continue; }
  pc = 0x4d07db; continue;
 }
 0x4d07db => {
  { let v: u32 = cpu.r16(0x8u32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4feb44u32); cpu.ecx = v; }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  pc = 0x4d080e; continue;
 }
 0x4d07eb => {
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x4d0800); f_004cef28(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4d080b; continue; }
  pc = 0x4d0807; continue;
 }
 0x4d0807 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4d080b => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x4d080e; continue;
 }
 0x4d080e => {
  { let v: u32 = cpu.r16(0xcu32.wrapping_add(cpu.ebp)) as u32; cpu.ecx = v; }
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, cpu.ecx); cpu.eax = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0820(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0820); }
 let mut pc: u32 = 0x4d0820;
 loop { match pc {
 0x4d0820 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d0829); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d082b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d082b); }
 let mut pc: u32 = 0x4d082b;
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
 0x4d082b => {
  { let v: u32 = 0x4d7440u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0840(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0840); }
 let mut pc: u32 = 0x4d0840;
 loop { match pc {
 0x4d0840 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0848(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0848); }
 let mut pc: u32 = 0x4d0848;
 loop { match pc {
 0x4d0848 => {
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0850(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0850); }
 let mut pc: u32 = 0x4d0850;
 loop { match pc {
 0x4d0850 => {
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d0859); f_00434280(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d085b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d085b); }
 let mut pc: u32 = 0x4d085b;
 loop { match pc {
 0x4d085b => {
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d0864); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0866(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0866); }
 let mut pc: u32 = 0x4d0866;
 loop { match pc {
 0x4d0866 => {
  { let v: u32 = 0xffffff6cu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_00407ab0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0871(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0871); }
 let mut pc: u32 = 0x4d0871;
 loop { match pc {
 0x4d0871 => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0879(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0879); }
 let mut pc: u32 = 0x4d0879;
 loop { match pc {
 0x4d0879 => {
  { let v: u32 = 0xffffffccu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0881(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0881); }
 let mut pc: u32 = 0x4d0881;
 loop { match pc {
 0x4d0881 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0889(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0889); }
 let mut pc: u32 = 0x4d0889;
 loop { match pc {
 0x4d0889 => {
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0891(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0891); }
 let mut pc: u32 = 0x4d0891;
 loop { match pc {
 0x4d0891 => {
  { let v: u32 = 0xffffffd8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0899(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0899); }
 let mut pc: u32 = 0x4d0899;
 loop { match pc {
 0x4d0899 => {
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d08a1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d08a1); }
 let mut pc: u32 = 0x4d08a1;
 loop { match pc {
 0x4d08a1 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d08a9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d08a9); }
 let mut pc: u32 = 0x4d08a9;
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
 0x4d08a9 => {
  { let v: u32 = 0x4d74d8u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d08c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d08c0); }
 let mut pc: u32 = 0x4d08c0;
 loop { match pc {
 0x4d08c0 => {
  { let v: u32 = 0xfffffeccu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_00419d00(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d08cb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d08cb); }
 let mut pc: u32 = 0x4d08cb;
 loop { match pc {
 0x4d08cb => {
  { let v: u32 = 0xfffffea0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_00407b30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d08d6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d08d6); }
 let mut pc: u32 = 0x4d08d6;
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
 0x4d08d6 => {
  { let v: u32 = 0x4d7628u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d08e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d08e0); }
 let mut pc: u32 = 0x4d08e0;
 loop { match pc {
 0x4d08e0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x18u32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d08eb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d08eb); }
 let mut pc: u32 = 0x4d08eb;
 loop { match pc {
 0x4d08eb => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x1cu32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d08f6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d08f6); }
 let mut pc: u32 = 0x4d08f6;
 loop { match pc {
 0x4d08f6 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x20u32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0901(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0901); }
 let mut pc: u32 = 0x4d0901;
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
 0x4d0901 => {
  { let v: u32 = 0x4d7658u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0910(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0910); }
 let mut pc: u32 = 0x4d0910;
 loop { match pc {
 0x4d0910 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x18u32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d091b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d091b); }
 let mut pc: u32 = 0x4d091b;
 loop { match pc {
 0x4d091b => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x1cu32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0926(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0926); }
 let mut pc: u32 = 0x4d0926;
 loop { match pc {
 0x4d0926 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x20u32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0931(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0931); }
 let mut pc: u32 = 0x4d0931;
 loop { match pc {
 0x4d0931 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x24u32); cpu.ecx = v; }
  f_0049a160(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d093c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d093c); }
 let mut pc: u32 = 0x4d093c;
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
 0x4d093c => {
  { let v: u32 = 0x4d7690u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0950(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0950); }
 let mut pc: u32 = 0x4d0950;
 loop { match pc {
 0x4d0950 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0958(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0958); }
 let mut pc: u32 = 0x4d0958;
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
 0x4d0958 => {
  { let v: u32 = 0x4d76d0u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0970(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0970); }
 let mut pc: u32 = 0x4d0970;
 loop { match pc {
 0x4d0970 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d0979); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d097b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d097b); }
 let mut pc: u32 = 0x4d097b;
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
 0x4d097b => {
  { let v: u32 = 0x4d76f8u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0990(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0990); }
 let mut pc: u32 = 0x4d0990;
 loop { match pc {
 0x4d0990 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0998(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0998); }
 let mut pc: u32 = 0x4d0998;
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
 0x4d0998 => {
  { let v: u32 = 0x4d7720u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d09b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d09b0); }
 let mut pc: u32 = 0x4d09b0;
 loop { match pc {
 0x4d09b0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d09b8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d09b8); }
 let mut pc: u32 = 0x4d09b8;
 loop { match pc {
 0x4d09b8 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x18u32); cpu.ecx = v; }
  f_0049a160(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d09c3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d09c3); }
 let mut pc: u32 = 0x4d09c3;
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
 0x4d09c3 => {
  { let v: u32 = 0x4d7748u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d09d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d09d0); }
 let mut pc: u32 = 0x4d09d0;
 loop { match pc {
 0x4d09d0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_00424820(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d09d8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d09d8); }
 let mut pc: u32 = 0x4d09d8;
 loop { match pc {
 0x4d09d8 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x8u32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d09e3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d09e3); }
 let mut pc: u32 = 0x4d09e3;
 loop { match pc {
 0x4d09e3 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xcu32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d09ee(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d09ee); }
 let mut pc: u32 = 0x4d09ee;
 loop { match pc {
 0x4d09ee => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x40u32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d09f9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d09f9); }
 let mut pc: u32 = 0x4d09f9;
 loop { match pc {
 0x4d09f9 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x44u32); cpu.ecx = v; }
  f_00403320(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0a04(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0a04); }
 let mut pc: u32 = 0x4d0a04;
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
 0x4d0a04 => {
  { let v: u32 = 0x4d7778u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0a10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0a10); }
 let mut pc: u32 = 0x4d0a10;
 loop { match pc {
 0x4d0a10 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_00424820(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0a18(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0a18); }
 let mut pc: u32 = 0x4d0a18;
 loop { match pc {
 0x4d0a18 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x40u32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0a23(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0a23); }
 let mut pc: u32 = 0x4d0a23;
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
 0x4d0a23 => {
  { let v: u32 = 0x4d77c0u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0a30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0a30); }
 let mut pc: u32 = 0x4d0a30;
 loop { match pc {
 0x4d0a30 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_00424820(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0a38(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0a38); }
 let mut pc: u32 = 0x4d0a38;
 loop { match pc {
 0x4d0a38 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x8u32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0a43(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0a43); }
 let mut pc: u32 = 0x4d0a43;
 loop { match pc {
 0x4d0a43 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xcu32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0a4e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0a4e); }
 let mut pc: u32 = 0x4d0a4e;
 loop { match pc {
 0x4d0a4e => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x40u32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0a59(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0a59); }
 let mut pc: u32 = 0x4d0a59;
 loop { match pc {
 0x4d0a59 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x44u32); cpu.ecx = v; }
  f_00403320(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0a64(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0a64); }
 let mut pc: u32 = 0x4d0a64;
 loop { match pc {
 0x4d0a64 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_00424820(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0a6c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0a6c); }
 let mut pc: u32 = 0x4d0a6c;
 loop { match pc {
 0x4d0a6c => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x40u32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0a77(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0a77); }
 let mut pc: u32 = 0x4d0a77;
 loop { match pc {
 0x4d0a77 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_00424820(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0a7f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0a7f); }
 let mut pc: u32 = 0x4d0a7f;
 loop { match pc {
 0x4d0a7f => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x40u32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0a8a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0a8a); }
 let mut pc: u32 = 0x4d0a8a;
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
 0x4d0a8a => {
  { let v: u32 = 0x4d77f0u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0aa0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0aa0); }
 let mut pc: u32 = 0x4d0aa0;
 loop { match pc {
 0x4d0aa0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_00424820(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0aa8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0aa8); }
 let mut pc: u32 = 0x4d0aa8;
 loop { match pc {
 0x4d0aa8 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x40u32); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0ab3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0ab3); }
 let mut pc: u32 = 0x4d0ab3;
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
 0x4d0ab3 => {
  { let v: u32 = 0x4d7858u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0ac0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0ac0); }
 let mut pc: u32 = 0x4d0ac0;
 loop { match pc {
 0x4d0ac0 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0ac8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0ac8); }
 let mut pc: u32 = 0x4d0ac8;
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
 0x4d0ac8 => {
  { let v: u32 = 0x4d7888u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0ae0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0ae0); }
 let mut pc: u32 = 0x4d0ae0;
 loop { match pc {
 0x4d0ae0 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0ae8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0ae8); }
 let mut pc: u32 = 0x4d0ae8;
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
 0x4d0ae8 => {
  { let v: u32 = 0x4d78b0u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0b00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0b00); }
 let mut pc: u32 = 0x4d0b00;
 loop { match pc {
 0x4d0b00 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0b08(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0b08); }
 let mut pc: u32 = 0x4d0b08;
 loop { match pc {
 0x4d0b08 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d0b11); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0b13(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0b13); }
 let mut pc: u32 = 0x4d0b13;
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
 0x4d0b13 => {
  { let v: u32 = 0x4d78d8u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0b20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0b20); }
 let mut pc: u32 = 0x4d0b20;
 loop { match pc {
 0x4d0b20 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0b28(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0b28); }
 let mut pc: u32 = 0x4d0b28;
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
 0x4d0b28 => {
  { let v: u32 = 0x4d7908u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0b40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0b40); }
 let mut pc: u32 = 0x4d0b40;
 loop { match pc {
 0x4d0b40 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0b48(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0b48); }
 let mut pc: u32 = 0x4d0b48;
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
 0x4d0b48 => {
  { let v: u32 = 0x4d7930u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0b60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0b60); }
 let mut pc: u32 = 0x4d0b60;
 loop { match pc {
 0x4d0b60 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0b68(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0b68); }
 let mut pc: u32 = 0x4d0b68;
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
 0x4d0b68 => {
  { let v: u32 = 0x4d7958u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0b80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0b80); }
 let mut pc: u32 = 0x4d0b80;
 loop { match pc {
 0x4d0b80 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0b88(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0b88); }
 let mut pc: u32 = 0x4d0b88;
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
 0x4d0b88 => {
  { let v: u32 = 0x4d7980u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0ba0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0ba0); }
 let mut pc: u32 = 0x4d0ba0;
 loop { match pc {
 0x4d0ba0 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0ba8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0ba8); }
 let mut pc: u32 = 0x4d0ba8;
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
 0x4d0ba8 => {
  { let v: u32 = 0x4d79a8u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0bc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0bc0); }
 let mut pc: u32 = 0x4d0bc0;
 loop { match pc {
 0x4d0bc0 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0bc8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0bc8); }
 let mut pc: u32 = 0x4d0bc8;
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
 0x4d0bc8 => {
  { let v: u32 = 0x4d79d0u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0be0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0be0); }
 let mut pc: u32 = 0x4d0be0;
 loop { match pc {
 0x4d0be0 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0be8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0be8); }
 let mut pc: u32 = 0x4d0be8;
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
 0x4d0be8 => {
  { let v: u32 = 0x4d79f8u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0c00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0c00); }
 let mut pc: u32 = 0x4d0c00;
 loop { match pc {
 0x4d0c00 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0c08(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0c08); }
 let mut pc: u32 = 0x4d0c08;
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
 0x4d0c08 => {
  { let v: u32 = 0x4d7a20u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0c20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0c20); }
 let mut pc: u32 = 0x4d0c20;
 loop { match pc {
 0x4d0c20 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d0c29); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0c2b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0c2b); }
 let mut pc: u32 = 0x4d0c2b;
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
 0x4d0c2b => {
  { let v: u32 = 0x4d7a48u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0c40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0c40); }
 let mut pc: u32 = 0x4d0c40;
 loop { match pc {
 0x4d0c40 => {
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0c48(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0c48); }
 let mut pc: u32 = 0x4d0c48;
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
 0x4d0c48 => {
  { let v: u32 = 0x4d7a70u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0c60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0c60); }
 let mut pc: u32 = 0x4d0c60;
 loop { match pc {
 0x4d0c60 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0c68(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0c68); }
 let mut pc: u32 = 0x4d0c68;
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
 0x4d0c68 => {
  { let v: u32 = 0x4d7a98u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0c80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0c80); }
 let mut pc: u32 = 0x4d0c80;
 loop { match pc {
 0x4d0c80 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0c88(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0c88); }
 let mut pc: u32 = 0x4d0c88;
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
 0x4d0c88 => {
  { let v: u32 = 0x4d7ac0u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0ca0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0ca0); }
 let mut pc: u32 = 0x4d0ca0;
 loop { match pc {
 0x4d0ca0 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0ca8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0ca8); }
 let mut pc: u32 = 0x4d0ca8;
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
 0x4d0ca8 => {
  { let v: u32 = 0x4d7ae8u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0cc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0cc0); }
 let mut pc: u32 = 0x4d0cc0;
 loop { match pc {
 0x4d0cc0 => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0cc8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0cc8); }
 let mut pc: u32 = 0x4d0cc8;
 loop { match pc {
 0x4d0cc8 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x1u32; cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4d0cde; continue; }
  pc = 0x4d0cd6; continue;
 }
 0x4d0cd6 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 0x4d0cde => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0cdf(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0cdf); }
 let mut pc: u32 = 0x4d0cdf;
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
 0x4d0cdf => {
  { let v: u32 = 0x4d7b10u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0cf0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0cf0); }
 let mut pc: u32 = 0x4d0cf0;
 loop { match pc {
 0x4d0cf0 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0cf8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0cf8); }
 let mut pc: u32 = 0x4d0cf8;
 loop { match pc {
 0x4d0cf8 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x1u32; cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4d0d0e; continue; }
  pc = 0x4d0d06; continue;
 }
 0x4d0d06 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 0x4d0d0e => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0d0f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0d0f); }
 let mut pc: u32 = 0x4d0d0f;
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
 0x4d0d0f => {
  { let v: u32 = 0x4d7b40u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0d20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0d20); }
 let mut pc: u32 = 0x4d0d20;
 loop { match pc {
 0x4d0d20 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d0d29); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0d2b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0d2b); }
 let mut pc: u32 = 0x4d0d2b;
 loop { match pc {
 0x4d0d2b => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d0d34); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0d36(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0d36); }
 let mut pc: u32 = 0x4d0d36;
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
 0x4d0d36 => {
  { let v: u32 = 0x4d7b70u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0d40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0d40); }
 let mut pc: u32 = 0x4d0d40;
 loop { match pc {
 0x4d0d40 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_00424820(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0d48(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0d48); }
 let mut pc: u32 = 0x4d0d48;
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
 0x4d0d48 => {
  { let v: u32 = 0x4d7ba0u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0d60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0d60); }
 let mut pc: u32 = 0x4d0d60;
 loop { match pc {
 0x4d0d60 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_00424820(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0d68(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0d68); }
 let mut pc: u32 = 0x4d0d68;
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
 0x4d0d68 => {
  { let v: u32 = 0x4d7bc8u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0d80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0d80); }
 let mut pc: u32 = 0x4d0d80;
 loop { match pc {
 0x4d0d80 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d0d89); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0d8b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0d8b); }
 let mut pc: u32 = 0x4d0d8b;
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
 0x4d0d8b => {
  { let v: u32 = 0x4d7bf0u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0da0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0da0); }
 let mut pc: u32 = 0x4d0da0;
 loop { match pc {
 0x4d0da0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d0da9); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0dab(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0dab); }
 let mut pc: u32 = 0x4d0dab;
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
 0x4d0dab => {
  { let v: u32 = 0x4d7c18u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0dc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0dc0); }
 let mut pc: u32 = 0x4d0dc0;
 loop { match pc {
 0x4d0dc0 => {
  { let v: u32 = 0x28u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0dc8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0dc8); }
 let mut pc: u32 = 0x4d0dc8;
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
 0x4d0dc8 => {
  { let v: u32 = 0x4d7c40u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0de0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0de0); }
 let mut pc: u32 = 0x4d0de0;
 loop { match pc {
 0x4d0de0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d0de9); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0deb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0deb); }
 let mut pc: u32 = 0x4d0deb;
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
 0x4d0deb => {
  { let v: u32 = 0x4d7c68u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0e00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0e00); }
 let mut pc: u32 = 0x4d0e00;
 loop { match pc {
 0x4d0e00 => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049d760(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0e08(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0e08); }
 let mut pc: u32 = 0x4d0e08;
 loop { match pc {
 0x4d0e08 => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x164u32); cpu.ecx = v; }
  f_004a4940(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0e16(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0e16); }
 let mut pc: u32 = 0x4d0e16;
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
 0x4d0e16 => {
  { let v: u32 = 0x4d7c90u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0e20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0e20); }
 let mut pc: u32 = 0x4d0e20;
 loop { match pc {
 0x4d0e20 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049d760(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0e28(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0e28); }
 let mut pc: u32 = 0x4d0e28;
 loop { match pc {
 0x4d0e28 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x164u32); cpu.ecx = v; }
  f_004a4940(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0e36(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0e36); }
 let mut pc: u32 = 0x4d0e36;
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
 0x4d0e36 => {
  { let v: u32 = 0x4d7cc0u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0e40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0e40); }
 let mut pc: u32 = 0x4d0e40;
 loop { match pc {
 0x4d0e40 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d0e49); f_00434280(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0e4b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0e4b); }
 let mut pc: u32 = 0x4d0e4b;
 loop { match pc {
 0x4d0e4b => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d0e54); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0e56(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0e56); }
 let mut pc: u32 = 0x4d0e56;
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
 0x4d0e56 => {
  { let v: u32 = 0x4d7cf0u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0e60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0e60); }
 let mut pc: u32 = 0x4d0e60;
 loop { match pc {
 0x4d0e60 => {
  { let v: u32 = 0xfffffbe8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0e6b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0e6b); }
 let mut pc: u32 = 0x4d0e6b;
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
 0x4d0e6b => {
  { let v: u32 = 0x4d7d20u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0e80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0e80); }
 let mut pc: u32 = 0x4d0e80;
 loop { match pc {
 0x4d0e80 => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049d760(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0e88(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0e88); }
 let mut pc: u32 = 0x4d0e88;
 loop { match pc {
 0x4d0e88 => {
  { let v = 0x49a0c0u32; cpu.push(v); }
  { let v = 0xau32; cpu.push(v); }
  { let v = 0x10u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0x164u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d0e9f); f_004c21c2(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0ea0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0ea0); }
 let mut pc: u32 = 0x4d0ea0;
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
 0x4d0ea0 => {
  { let v: u32 = 0x4d7d48u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0eb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0eb0); }
 let mut pc: u32 = 0x4d0eb0;
 loop { match pc {
 0x4d0eb0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049d760(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0eb8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0eb8); }
 let mut pc: u32 = 0x4d0eb8;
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
 0x4d0eb8 => {
  { let v: u32 = 0x4d7d78u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0ed0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0ed0); }
 let mut pc: u32 = 0x4d0ed0;
 loop { match pc {
 0x4d0ed0 => {
  { let v: u32 = cpu.r32(0xffffffbcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0ed8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0ed8); }
 let mut pc: u32 = 0x4d0ed8;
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
 0x4d0ed8 => {
  { let v: u32 = 0x4d7da0u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0ef0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0ef0); }
 let mut pc: u32 = 0x4d0ef0;
 loop { match pc {
 0x4d0ef0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d0ef9); f_00434280(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0efb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0efb); }
 let mut pc: u32 = 0x4d0efb;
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
 0x4d0efb => {
  { let v: u32 = 0x4d7dc8u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0f10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0f10); }
 let mut pc: u32 = 0x4d0f10;
 loop { match pc {
 0x4d0f10 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d0f19); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0f1b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0f1b); }
 let mut pc: u32 = 0x4d0f1b;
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
 0x4d0f1b => {
  { let v: u32 = 0x4d7df0u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0f30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0f30); }
 let mut pc: u32 = 0x4d0f30;
 loop { match pc {
 0x4d0f30 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0f38(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0f38); }
 let mut pc: u32 = 0x4d0f38;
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
 0x4d0f38 => {
  { let v: u32 = 0x4d7e18u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0f50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0f50); }
 let mut pc: u32 = 0x4d0f50;
 loop { match pc {
 0x4d0f50 => {
  { let v: u32 = 0xffffffc4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0f58(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0f58); }
 let mut pc: u32 = 0x4d0f58;
 loop { match pc {
 0x4d0f58 => {
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0f60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0f60); }
 let mut pc: u32 = 0x4d0f60;
 loop { match pc {
 0x4d0f60 => {
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d0f69); f_00434280(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0f6b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0f6b); }
 let mut pc: u32 = 0x4d0f6b;
 loop { match pc {
 0x4d0f6b => {
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d0f74); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0f76(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0f76); }
 let mut pc: u32 = 0x4d0f76;
 loop { match pc {
 0x4d0f76 => {
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_00407ab0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0f7e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0f7e); }
 let mut pc: u32 = 0x4d0f7e;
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
 0x4d0f7e => {
  { let v: u32 = 0x4d7e40u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0f90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0f90); }
 let mut pc: u32 = 0x4d0f90;
 loop { match pc {
 0x4d0f90 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0f98(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0f98); }
 let mut pc: u32 = 0x4d0f98;
 loop { match pc {
 0x4d0f98 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d0fa1); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0fa3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0fa3); }
 let mut pc: u32 = 0x4d0fa3;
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
 0x4d0fa3 => {
  { let v: u32 = 0x4d7e88u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0fb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0fb0); }
 let mut pc: u32 = 0x4d0fb0;
 loop { match pc {
 0x4d0fb0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d0fb9); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0fbb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0fbb); }
 let mut pc: u32 = 0x4d0fbb;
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
 0x4d0fbb => {
  { let v: u32 = 0x4d7eb8u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0fd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0fd0); }
 let mut pc: u32 = 0x4d0fd0;
 loop { match pc {
 0x4d0fd0 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0fd8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0fd8); }
 let mut pc: u32 = 0x4d0fd8;
 loop { match pc {
 0x4d0fd8 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d0fe1); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0fe3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0fe3); }
 let mut pc: u32 = 0x4d0fe3;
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
 0x4d0fe3 => {
  { let v: u32 = 0x4d7ee0u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0ff0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0ff0); }
 let mut pc: u32 = 0x4d0ff0;
 loop { match pc {
 0x4d0ff0 => {
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d0ff8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d0ff8); }
 let mut pc: u32 = 0x4d0ff8;
 loop { match pc {
 0x4d0ff8 => {
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1000(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1000); }
 let mut pc: u32 = 0x4d1000;
 loop { match pc {
 0x4d1000 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1008(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1008); }
 let mut pc: u32 = 0x4d1008;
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
 0x4d1008 => {
  { let v: u32 = 0x4d7f10u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1020(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1020); }
 let mut pc: u32 = 0x4d1020;
 loop { match pc {
 0x4d1020 => {
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1028(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1028); }
 let mut pc: u32 = 0x4d1028;
 loop { match pc {
 0x4d1028 => {
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1030(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1030); }
 let mut pc: u32 = 0x4d1030;
 loop { match pc {
 0x4d1030 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1038(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1038); }
 let mut pc: u32 = 0x4d1038;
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
 0x4d1038 => {
  { let v: u32 = 0x4d7f48u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1050(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1050); }
 let mut pc: u32 = 0x4d1050;
 loop { match pc {
 0x4d1050 => {
  { let v: u32 = cpu.r32(0xffffff70u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d105c); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d105e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d105e); }
 let mut pc: u32 = 0x4d105e;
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
 0x4d105e => {
  { let v: u32 = 0x4d7f80u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1070(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1070); }
 let mut pc: u32 = 0x4d1070;
 loop { match pc {
 0x4d1070 => {
  { let v: u32 = cpu.r32(0xffffffbcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d1079); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d107b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d107b); }
 let mut pc: u32 = 0x4d107b;
 loop { match pc {
 0x4d107b => {
  { let v: u32 = cpu.r32(0xffffffbcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d1084); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1086(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1086); }
 let mut pc: u32 = 0x4d1086;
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
 0x4d1086 => {
  { let v: u32 = 0x4d7fa8u32; cpu.eax = v; }
  pc = 0x4c1cc0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1090(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1090); }
 let mut pc: u32 = 0x4d1090;
 loop { match pc {
 0x4d1090 => {
  { let v: u32 = cpu.r32(0xffffffb8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d1099); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d109b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d109b); }
 let mut pc: u32 = 0x4d109b;
 loop { match pc {
 0x4d109b => {
  { let v: u32 = cpu.r32(0xffffffb8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049d760(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d10a3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d10a3); }
 let mut pc: u32 = 0x4d10a3;
 loop { match pc {
 0x4d10a3 => {
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d10ac); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d10ae(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d10ae); }
 let mut pc: u32 = 0x4d10ae;
 loop { match pc {
 0x4d10ae => {
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d10b7); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d10b9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d10b9); }
 let mut pc: u32 = 0x4d10b9;
 loop { match pc {
 0x4d10b9 => {
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d10c2); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d10c4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d10c4); }
 let mut pc: u32 = 0x4d10c4;
 loop { match pc {
 0x4d10c4 => {
  { let v: u32 = cpu.r32(0xffffffb8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d10cd); f_004247c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d10cf(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d10cf); }
 let mut pc: u32 = 0x4d10cf;
 loop { match pc {
 0x4d10cf => {
  { let v: u32 = cpu.r32(0xffffffb8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d10d8); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d10da(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d10da); }
 let mut pc: u32 = 0x4d10da;
 loop { match pc {
 0x4d10da => {
  { let v: u32 = cpu.r32(0xffffffbcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d10e2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d10e2); }
 let mut pc: u32 = 0x4d10e2;
 loop { match pc {
 0x4d10e2 => {
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d10ea(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d10ea); }
 let mut pc: u32 = 0x4d10ea;
 loop { match pc {
 0x4d10ea => {
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d10f3); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d10f5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d10f5); }
 let mut pc: u32 = 0x4d10f5;
 loop { match pc {
 0x4d10f5 => {
  { let v: u32 = cpu.r32(0xffffffc0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d10fd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d10fd); }
 let mut pc: u32 = 0x4d10fd;
 loop { match pc {
 0x4d10fd => {
  { let v: u32 = cpu.r32(0xffffffbcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1105(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1105); }
 let mut pc: u32 = 0x4d1105;
 loop { match pc {
 0x4d1105 => {
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4d110e); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004d1110(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4d1110); }
 let mut pc: u32 = 0x4d1110;
 loop { match pc {
 0x4d1110 => {
  { let v: u32 = cpu.r32(0xffffffc0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_0049a0c0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
