#![allow(warnings)]
use recomp_runtime::Cpu;
use super::*;

pub fn f_004c1a10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c1a10); }
 let mut pc: u32 = 0x4c1a10;
 loop { match pc {
 0x4c1a10 => {
  { let v = 0x174u32; cpu.push(v); }
  { let v = 0x4c1a70u32; cpu.push(v); }
  { let v = 0x4fe6a0u32; cpu.push(v); }
  { let v = 0x4e0c08u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x4fe70cu32; cpu.push(v); }
  { let v: u32 = 0x9b3ad0u32; cpu.ecx = v; }
  cpu.push(0x4c1a35); f_004242c0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c1a50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c1a50); }
 let mut pc: u32 = 0x4c1a50;
 loop { match pc {
 0x4243d0 => {
  { let v: u32 = cpu.r32(0x504248u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x42441a; continue; }
  pc = 0x4243dc; continue;
 }
 0x4243dc => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x28u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x24u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x504248u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.zf { pc = 0x42441a; continue; }
  pc = 0x424401; continue;
 }
 0x424401 => {
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.eax)), cpu.esi); }
  if !cpu.zf { pc = 0x424413; continue; }
  pc = 0x424406; continue;
 }
 0x424406 => {
  { let v: u32 = 0x0u32; cpu.w32(0x20u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x504248u32); cpu.ecx = v; }
  pc = 0x424413; continue;
 }
 0x424413 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.zf { pc = 0x424401; continue; }
  pc = 0x42441a; continue;
 }
 0x42441a => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x424431; continue; }
  pc = 0x424421; continue;
 }
 0x424421 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x424427); f_004c2085(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  pc = 0x424431; continue;
 }
 0x424431 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c1a50 => {
  { let v: u8 = cpu.r8(0x9b3afcu32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x4c1a6e; continue; }
  pc = 0x4c1a5c; continue;
 }
 0x4c1a5c => {
  { let v: u8 = (cpu.ecx as u8) | (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x9b3afcu32, v); }
  { let v: u32 = 0x9b3ad0u32; cpu.ecx = v; }
  pc = 0x4243d0; continue;
 }
 0x4c1a6e => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c1a70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c1a70); }
 let mut pc: u32 = 0x4c1a70;
 loop { match pc {
 0x4c1a70 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d48fbu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x174u32; cpu.push(v); }
  cpu.push(0x4c1a90); f_00424780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x4c1ab9; continue; }
  pc = 0x4c1aa3; continue;
 }
 0x4c1aa3 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x4c1aaa); f_004c1ae0(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c1ab9 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c1ad0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c1ad0); }
 let mut pc: u32 = 0x4c1ad0;
 loop { match pc {
 0x4c1ad0 => {
  { let v: u32 = 0x9b3ad0u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c1ae0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c1ae0); }
 let mut pc: u32 = 0x4c1ae0;
 loop { match pc {
 0x4c1ae0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x4c1ae8); f_004b07f0(cpu);
  { let v: u32 = 0x4d6878u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x170u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c1b00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c1b00); }
 let mut pc: u32 = 0x4c1b00;
 loop { match pc {
 0x4c1b00 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x4c1b08); f_004c1b20(cpu);
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.esp)), 0x1u8); }
  if cpu.zf { pc = 0x4c1b18; continue; }
  pc = 0x4c1b0f; continue;
 }
 0x4c1b0f => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c1b15); f_004247c0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x4c1b18; continue;
 }
 0x4c1b18 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c1b20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c1b20); }
 let mut pc: u32 = 0x4c1b20;
 loop { match pc {
 0x4c1b20 => {
  f_004b0890(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c1b30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c1b30); }
 let mut pc: u32 = 0x4c1b30;
 loop { match pc {
 0x4c1b30 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x4c1b38); f_004b07f0(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x4d6878u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x170u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c1b50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c1b50); }
 let mut pc: u32 = 0x4c1b50;
 loop { match pc {
 0x4c1b50 => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x170u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x4c1b62; continue; }
  pc = 0x4c1b5c; continue;
 }
 0x4c1b5c => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c1b62); f_004c11c0(cpu);
  pc = 0x4c1b62; continue;
 }
 0x4c1b62 => {
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c1b70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c1b70); }
 let mut pc: u32 = 0x4c1b70;
 loop { match pc {
 0x4c1b70 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c1b76); f_004c498b(cpu);
  { let v = cpu.r32(0xd3f8dcu32); cpu.push(v); }
  cpu.push(0x4c1b81); f_004c5058(cpu);
  { let v: u32 = cpu.r32(0xd3f8dcu32); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xd3f8d8u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.edx); cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if !cpu.cf { pc = 0x4c1bd6; continue; }
  pc = 0x4c1b99; continue;
 }
 0x4c1b99 => {
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x4c1b9f); f_004c5058(cpu);
  { let v: u32 = cpu.eax.wrapping_add(0x10u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xd3f8dcu32); cpu.push(v); }
  cpu.push(0x4c1bae); f_004c4f20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4c1bb9; continue; }
  pc = 0x4c1bb5; continue;
 }
 0x4c1bb5 => {
  { let v: u32 = cpu.xor32(cpu.esi, cpu.esi); cpu.esi = v; }
  pc = 0x4c1be5; continue;
 }
 0x4c1bb9 => {
  { let v: u32 = cpu.r32(0xd3f8d8u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.r32(0xd3f8dcu32)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xd3f8dcu32, v); }
  { let v: u32 = cpu.sar32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xd3f8d8u32, v); }
  pc = 0x4c1bd6; continue;
 }
 0x4c1bd6 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.add32(cpu.r32(0xd3f8d8u32), 0x4u32); cpu.w32(0xd3f8d8u32, v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x4c1be5; continue;
 }
 0x4c1be5 => {
  cpu.push(0x4c1bea); f_004c4994(cpu);
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c1bee(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c1bee); }
 let mut pc: u32 = 0x4c1bee;
 loop { match pc {
 0x4c1bee => {
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x4c1bf7); f_004c1b70(cpu);
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c1c00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c1c00); }
 let mut pc: u32 = 0x4c1c00;
 loop { match pc {
 0x4c1c00 => {
  { let v = 0x80u32; cpu.push(v); }
  cpu.push(0x4c1c0a); f_004c3a16(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xd3f8dcu32, v); }
  if !cpu.zf { pc = 0x4c1c21; continue; }
  pc = 0x4c1c14; continue;
 }
 0x4c1c14 => {
  { let v = 0x18u32; cpu.push(v); }
  cpu.push(0x4c1c1b); f_004c4d7b(cpu);
  { let v: u32 = cpu.r32(0xd3f8dcu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c1c21; continue;
 }
 0x4c1c21 => {
  { let v: u32 = cpu.and32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x0u32); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xd3f8dcu32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xd3f8d8u32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c1c2f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c1c2f); }
 let mut pc: u32 = 0x4c1c2f;
 loop { match pc {
 0x4c1c2f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0xcu32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ebp = v; }
  pc = cpu.eax; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c1c63(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c1c63); }
 let mut pc: u32 = 0x4c1c63;
 loop { match pc {
 0x4c1c63 => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let a = cpu.r32(0x0u32.wrapping_add(cpu.esp)); let b = cpu.eax; { let v: u32 = b; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); } { let v: u32 = a; cpu.eax = v; } }
  pc = cpu.eax; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c1c6a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c1c6a); }
 let mut pc: u32 = 0x4c1c6a;
 loop { match pc {
 0x4c1c6a => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let a = cpu.r32(0x0u32.wrapping_add(cpu.esp)); let b = cpu.eax; { let v: u32 = b; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); } { let v: u32 = a; cpu.eax = v; } }
  pc = cpu.eax; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c1c71(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c1c71); }
 let mut pc: u32 = 0x4c1c71;
 loop { match pc {
 0x4c1c71 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x4c1c99u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1c99); f_004cf440(cpu);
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
pub fn f_004c1cf6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c1cf6); }
 let mut pc: u32 = 0x4c1cf6;
 loop { match pc {
 0x4c1cf6 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)), 0x0u32); cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x4c1d4au32; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1d3b); f_004c58a0(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c1d4a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c1d4a); }
 let mut pc: u32 = 0x4c1d4a;
 loop { match pc {
 0x4c1d4a => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { cpu.df = false; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1d6a); f_004c509d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c1d6f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c1d6f); }
 let mut pc: u32 = 0x4c1d6f;
 loop { match pc {
 0x4c1d6f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x34u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x4c1e25u32; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x4c1df7u32; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xffffffd8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = 0x1u32; cpu.w32(0xffffffccu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(v); }
  cpu.push(0x4c1dee); f_004c5953(cpu);
  let t = cpu.r32(0x68u32.wrapping_add(cpu.eax)); cpu.push(0x4c1df1); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xffffffccu32.wrapping_add(cpu.ebp), v); }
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
pub fn f_004c1e25(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c1e25); }
 let mut pc: u32 = 0x4c1e25;
 loop { match pc {
 0x4c1e25 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x66u32; cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c1e48; continue; }
  pc = 0x4c1e39; continue;
 }
 0x4c1e39 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x24u32.wrapping_add(cpu.eax), v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x4c1e95; continue;
 }
 0x4c1e48 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.eax)); cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1e6f); f_004c509d(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x24u32.wrapping_add(cpu.eax)), 0x0u32); }
  if !cpu.zf { pc = 0x4c1e86; continue; }
  pc = 0x4c1e7b; continue;
 }
 0x4c1e7b => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1e86); f_004c1c71(cpu);
  pc = 0x4c1e86; continue;
 }
 0x4c1e86 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebx)); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.ebp = v; }
  pc = cpu.r32(0x18u32.wrapping_add(cpu.ebx)); continue;
 }
 0x4c1e95 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c1e9a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c1e9a); }
 let mut pc: u32 = 0x4c1e9a;
 loop { match pc {
 0x4c1e9a => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.edi)); cpu.ebx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  if (cpu.sf != cpu.of) { pc = 0x4c1ef1; continue; }
  pc = 0x4c1eb8; continue;
 }
 0x4c1eb8 => {
  { cpu.sub32(cpu.esi, 0xffffffffu32); }
  if !cpu.zf { pc = 0x4c1ec2; continue; }
  pc = 0x4c1ebd; continue;
 }
 0x4c1ebd => {
  cpu.push(0x4c1ec2); f_004c5a1b(cpu);
  pc = 0x4c1ec2; continue;
 }
 0x4c1ec2 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(4))), cpu.ecx); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  if (cpu.sf == cpu.of) { pc = 0x4c1ed7; continue; }
  pc = 0x4c1ed2; continue;
 }
 0x4c1ed2 => {
  { cpu.sub32(cpu.ecx, cpu.r32(0x8u32.wrapping_add(cpu.eax))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4c1edc; continue; }
  pc = 0x4c1ed7; continue;
 }
 0x4c1ed7 => {
  { cpu.sub32(cpu.esi, 0xffffffffu32); }
  if !cpu.zf { pc = 0x4c1ee8; continue; }
  pc = 0x4c1edc; continue;
 }
 0x4c1edc => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c1ee8; continue;
 }
 0x4c1ee8 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if (cpu.sf == cpu.of) { pc = 0x4c1eb8; continue; }
  pc = 0x4c1eee; continue;
 }
 0x4c1eee => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x4c1ef1; continue;
 }
 0x4c1ef1 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { cpu.sub32(cpu.eax, cpu.r32(0xcu32.wrapping_add(cpu.edi))); }
  if (!cpu.cf && !cpu.zf) { pc = 0x4c1f05; continue; }
  pc = 0x4c1f01; continue;
 }
 0x4c1f01 => {
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (cpu.cf || cpu.zf) { pc = 0x4c1f0a; continue; }
  pc = 0x4c1f05; continue;
 }
 0x4c1f05 => {
  cpu.push(0x4c1f0a); f_004c5a1b(cpu);
  pc = 0x4c1f0a; continue;
 }
 0x4c1f0a => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c1f18(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c1f18); }
 let mut pc: u32 = 0x4c1f18;
 loop { match pc {
 0x4c1f18 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x4c1f30u32; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c1f30); f_004cf440(cpu);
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
pub fn f_004c1f38(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c1f38); }
 let mut pc: u32 = 0x4c1f38;
 loop { match pc {
 0x4c1f38 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.r32(0x4u32.wrapping_add(cpu.ecx)), 0x6u32); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  if cpu.zf { pc = 0x4c1f59; continue; }
  pc = 0x4c1f4a; continue;
 }
 0x4c1f4a => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x3u32; cpu.eax = v; }
  pc = 0x4c1f59; continue;
 }
 0x4c1f59 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c1f5a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c1f5a); }
 let mut pc: u32 = 0x4c1f5a;
 loop { match pc {
 0x4c1f5a => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0xfffffffeu32; cpu.push(v); }
  { let v = 0x4c1f38u32; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  pc = 0x4c1f77; continue;
 }
 0x4c1f77 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0xffffffffu32); }
  if cpu.zf { pc = 0x4c1fb4; continue; }
  pc = 0x4c1f86; continue;
 }
 0x4c1f86 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x24u32.wrapping_add(cpu.esp))); }
  if cpu.zf { pc = 0x4c1fb4; continue; }
  pc = 0x4c1f8c; continue;
 }
 0x4c1f8c => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(2)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.ebx).wrapping_add(cpu.esi.wrapping_mul(4))), 0x0u32); }
  if !cpu.zf { pc = 0x4c1fb2; continue; }
  pc = 0x4c1fa0; continue;
 }
 0x4c1fa0 => {
  { let v = 0x101u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.eax = v; }
  cpu.push(0x4c1fae); f_004c1fee(cpu);
  let t = cpu.r32(0x8u32.wrapping_add(cpu.ebx).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.push(0x4c1fb2); cpu.call(t);
  pc = 0x4c1fb2; continue;
 }
 0x4c1fb2 => {
  pc = 0x4c1f77; continue;
 }
 0x4c1fb4 => {
  { let v: u32 = cpu.pop(); cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c1fc2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c1fc2); }
 let mut pc: u32 = 0x4c1fc2;
 loop { match pc {
 0x4c1fc2 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.ecx)), 0x4c1f38u32); }
  if !cpu.zf { pc = 0x4c1fe4; continue; }
  pc = 0x4c1fd4; continue;
 }
 0x4c1fd4 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ecx)), cpu.edx); }
  if !cpu.zf { pc = 0x4c1fe4; continue; }
  pc = 0x4c1fdf; continue;
 }
 0x4c1fdf => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x4c1fe4; continue;
 }
 0x4c1fe4 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c1fe5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c1fe5); }
 let mut pc: u32 = 0x4c1fe5;
 loop { match pc {
 0x4c1fe5 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x4fe720u32; cpu.ebx = v; }
  pc = 0x4c1ff8; continue;
 }
 0x4c1ff8 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c1fee(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c1fee); }
 let mut pc: u32 = 0x4c1fee;
 loop { match pc {
 0x4c1fee => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x4fe720u32; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c2006(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c2006); }
 let mut pc: u32 = 0x4c2006;
 loop { match pc {
 0x4c2006 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = 0x1bu32; cpu.push(v); }
  { let v: u32 = 0x4d68bcu32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x4c2016); f_004c5a9a(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x4c2025; continue; }
  pc = 0x4c201e; continue;
 }
 0x4c201e => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c2024); f_004c377e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c2025; continue;
 }
 0x4c2025 => {
  { let v = 0x1bu32; cpu.push(v); }
  cpu.push(0x4c202c); f_004c5afb(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c202f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c202f); }
 let mut pc: u32 = 0x4c202f;
 loop { match pc {
 0x4c202f => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x4c2037); f_004c2006(cpu);
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.esp)), 0x1u8); }
  if cpu.zf { pc = 0x4c2045; continue; }
  pc = 0x4c203e; continue;
 }
 0x4c203e => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c2044); f_004c2085(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c2045; continue;
 }
 0x4c2045 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c204b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c204b); }
 let mut pc: u32 = 0x4c204b;
 loop { match pc {
 0x4c204b => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.sub32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x8u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = 0x4d68c0u32; cpu.esi = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4d51c8u32); cpu.push(0x4c207f); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c2085(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c2085); }
 let mut pc: u32 = 0x4c2085;
 loop { match pc {
 0x4c2085 => {
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x4c208e); f_004c377e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c2090(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c2090); }
 let mut pc: u32 = 0x4c2090;
 loop { match pc {
 0x4c2090 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x4c209b); f_004c3a28(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c209e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c209e); }
 let mut pc: u32 = 0x4c209e;
 loop { match pc {
 0x4c209e => {
  cpu.push(0x4c20a3); f_004c20b6(cpu);
  cpu.push(0x4c20a8); f_004c5c48(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x9b3b04u32, v); }
  cpu.push(0x4c20b2); f_004c5bf8(cpu);
  {  }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c20b5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c20b5); }
 let mut pc: u32 = 0x4c20b5;
 loop { match pc {
 0x4c20b5 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c20b6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c20b6); }
 let mut pc: u32 = 0x4c20b6;
 loop { match pc {
 0x4c20b6 => {
  { let v: u32 = 0x4c6021u32; cpu.eax = v; }
  { let v: u32 = 0x4c5ccbu32; cpu.w32(0x4fe9f4u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4fe9f0u32, v); }
  { let v: u32 = 0x4c5d31u32; cpu.w32(0x4fe9f8u32, v); }
  { let v: u32 = 0x4c5c71u32; cpu.w32(0x4fe9fcu32, v); }
  { let v: u32 = 0x4c5d19u32; cpu.w32(0x4fea00u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4fea04u32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c20ee(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c20ee); }
 let mut pc: u32 = 0x4c20ee;
 loop { match pc {
 0x4c20ee => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0x42u32; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = 0x7fffffffu32; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c211c); f_004c61af(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  if cpu.sf { pc = 0x4c212e; continue; }
  pc = 0x4c2126; continue;
 }
 0x4c2126 => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u8 = cpu.and8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4c213b; continue;
 }
 0x4c212e => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x4c2139); f_004c6097(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c213b; continue;
 }
 0x4c213b => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c2140(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c2140); }
 let mut pc: u32 = 0x4c2140;
 loop { match pc {
 0x4c2140 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d68e0u32; cpu.push(v); }
  { let v = 0x4c69c4u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c216e; continue;
 }
 0x4c216e => {
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x10u32.wrapping_add(cpu.ebp))); }
  if (cpu.sf == cpu.of) { pc = 0x4c2189; continue; }
  pc = 0x4c2176; continue;
 }
 0x4c2176 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(0x4c217e); cpu.call(t);
  { let v: u32 = cpu.esi.wrapping_add(cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c216e; continue;
 }
 0x4c2189 => {
  { let v: u32 = 0x1u32; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.or32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x4c2199); f_004c21aa(cpu);
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(24);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c21aa(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c21aa); }
 let mut pc: u32 = 0x4c21aa;
 loop { match pc {
 0x4c21aa => {
  { cpu.sub32(cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x4c21c1; continue; }
  pc = 0x4c21b0; continue;
 }
 0x4c21b0 => {
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c21c1); f_004c2242(cpu);
  pc = 0x4c21c1; continue;
 }
 0x4c21c1 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c21c2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c21c2); }
 let mut pc: u32 = 0x4c21c2;
 loop { match pc {
 0x4c21c2 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d68f0u32; cpu.push(v); }
  { let v = 0x4c69c4u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)).wrapping_add(cpu.eax); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c21f9; continue;
 }
 0x4c21f9 => {
  { let v: u32 = cpu.dec32(cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  if cpu.sf { pc = 0x4c2209; continue; }
  pc = 0x4c21fe; continue;
 }
 0x4c21fe => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)).wrapping_sub(cpu.esi); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  let t = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(0x4c2207); cpu.call(t);
  pc = 0x4c21f9; continue;
 }
 0x4c2209 => {
  { let v: u32 = 0x1u32; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.or32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x4c2219); f_004c222a(cpu);
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c222a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c222a); }
 let mut pc: u32 = 0x4c222a;
 loop { match pc {
 0x4c222a => {
  { cpu.sub32(cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x4c2241; continue; }
  pc = 0x4c2230; continue;
 }
 0x4c2230 => {
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c2241); f_004c2242(cpu);
  pc = 0x4c2241; continue;
 }
 0x4c2241 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c2242(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c2242); }
 let mut pc: u32 = 0x4c2242;
 loop { match pc {
 0x4c2242 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d6900u32; cpu.push(v); }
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
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c226b; continue;
 }
 0x4c226b => {
  { let v: u32 = cpu.dec32(cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  if cpu.sf { pc = 0x4c228b; continue; }
  pc = 0x4c2270; continue;
 }
 0x4c2270 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  let t = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(0x4c227c); cpu.call(t);
  pc = 0x4c226b; continue;
 }
 0x4c228b => {
  { let v: u32 = cpu.or32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c227e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c227e); }
 let mut pc: u32 = 0x4c227e;
 loop { match pc {
 0x4c227e => {
  { let v = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c2286); f_004c22a0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c2288(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c2288); }
 let mut pc: u32 = 0x4c2288;
 loop { match pc {
 0x4c2288 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esp = v; }
  { let v: u32 = cpu.or32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c22a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c22a0); }
 let mut pc: u32 = 0x4c22a0;
 loop { match pc {
 0x4c22a0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0xe06d7363u32); }
  if cpu.zf { pc = 0x4c22b1; continue; }
  pc = 0x4c22ae; continue;
 }
 0x4c22ae => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c22b1 => {
  pc = 0x4c59ba; continue;
 }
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
pub fn f_004c22b8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c22b8); }
 let mut pc: u32 = 0x4c22b8;
 loop { match pc {
 0x4c22b8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff4u32); cpu.esp = v; }
  {  }
  { let v = cpu.fpu_control; cpu.w16(0xfffffffeu32.wrapping_add(cpu.ebp), v); }
  {  }
  { let v: u16 = cpu.r16(0xfffffffeu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u8 = cpu.or8(((cpu.eax >> 8) as u8), 0xcu8); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.fpu_control = cpu.r16(0xfffffffcu32.wrapping_add(cpu.ebp)); }
  { let v = cpu.fi64(cpu.st(0)); cpu.w64(0xfffffff4u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { cpu.fpu_control = cpu.r16(0xfffffffeu32.wrapping_add(cpu.ebp)); }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c22df(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c22df); }
 let mut pc: u32 = 0x4c22df;
 loop { match pc {
 0x4c22df => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0xffffu32; cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x4fe760u32); cpu.push(v); }
  cpu.push(0x4c22f7); f_004c72c7(cpu);
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xeu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u16 = (cpu.eax as u16) & 0x7ff0u16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v = cpu.ecx; cpu.push(v); }
  { cpu.sub16((cpu.eax as u16), 0x7ff0u16); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  if !cpu.zf { pc = 0x4c2365; continue; }
  pc = 0x4c2310; continue;
 }
 0x4c2310 => {
  cpu.push(0x4c2315); f_004c718f(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4c2348; continue; }
  pc = 0x4c231b; continue;
 }
 0x4c231b => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4c233a; continue; }
  pc = 0x4c2320; continue;
 }
 0x4c2320 => {
  { cpu.sub32(cpu.eax, 0x3u32); }
  if !cpu.zf { pc = 0x4c2348; continue; }
  pc = 0x4c2325; continue;
 }
 0x4c2325 => {
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0xbu32; cpu.push(v); }
  cpu.push(0x4c2335); f_004c6a9c(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  pc = 0x4c23aa; continue;
 }
 0x4c233a => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4c2341); f_004c72c7(cpu);
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c23aa; continue;
 }
 0x4c2348 => {
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf64(0x4d5390u32); cpu.set_st(0, v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0xbu32; cpu.push(v); }
  { let v = 0x8u32; cpu.push(v); }
  pc = 0x4c23a2; continue;
 }
 0x4c2365 => {
  cpu.push(0x4c236a); f_004c7154(cpu);
  { let v = cpu.st(0); cpu.wf64(0xfffffff8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf64(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if !cpu.zf { pc = 0x4c2388; continue; }
  pc = 0x4c237a; continue;
 }
 0x4c237a => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4c2381); f_004c72c7(cpu);
  { let v = cpu.rf64(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c23aa; continue;
 }
 0x4c2388 => {
  { cpu.and8((cpu.ebx as u8), 0x20u8); }
  if !cpu.zf { pc = 0x4c237a; continue; }
  pc = 0x4c238d; continue;
 }
 0x4c238d => {
  { let v = cpu.rf64(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0xbu32; cpu.push(v); }
  { let v = 0x10u32; cpu.push(v); }
  pc = 0x4c23a2; continue;
 }
 0x4c23a2 => {
  cpu.push(0x4c23a7); f_004c6af0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x1cu32); cpu.esp = v; }
  pc = 0x4c23aa; continue;
 }
 0x4c23aa => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c23ae(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c23ae); }
 let mut pc: u32 = 0x4c23ae;
 loop { match pc {
 0x4c23ae => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x20u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4c23bf); f_004c5953(cpu);
  { let v = 0x8u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { let v = 0x7u32; cpu.push(v); }
  { cpu.stos(4, true); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x4c23cf; continue;
 }
 0x4c23cf => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = 0x1u8; cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = (cpu.edx as u8) as u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.ecx & cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.eax, 3u32); cpu.eax = v; }
  { let v: u8 = cpu.shl8((cpu.ebx as u8), (cpu.ecx & 0xff)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if !cpu.zf { pc = 0x4c23cf; continue; }
  pc = 0x4c23ea; continue;
 }
 0x4c23ea => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x4c23f7; continue; }
  pc = 0x4c23f1; continue;
 }
 0x4c23f1 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  pc = 0x4c23f7; continue;
 }
 0x4c23f7 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = (cpu.eax as u8) as u32; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx & cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ebx, (cpu.ecx & 0xff)); cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.esi, 3u32); cpu.esi = v; }
  { let v: u8 = cpu.r8(0xffffffe0u32.wrapping_add(cpu.ebp).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x4c2417; continue; }
  pc = 0x4c2410; continue;
 }
 0x4c2410 => {
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x4c2417; continue; }
  pc = 0x4c2414; continue;
 }
 0x4c2414 => {
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  pc = 0x4c23f7; continue;
 }
 0x4c2417 => {
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  pc = 0x4c2419; continue;
 }
 0x4c2419 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x4c243d; continue; }
  pc = 0x4c241f; continue;
 }
 0x4c241f => {
  { let v: u32 = (cpu.eax as u8) as u32; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ecx & cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, (cpu.ecx & 0xff)); cpu.eax = v; }
  { let v: u32 = cpu.shr32(cpu.esi, 3u32); cpu.esi = v; }
  { let v: u8 = cpu.r8(0xffffffe0u32.wrapping_add(cpu.ebp).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.eax as u8)); }
  if !cpu.zf { pc = 0x4c2439; continue; }
  pc = 0x4c2436; continue;
 }
 0x4c2436 => {
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  pc = 0x4c2419; continue;
 }
 0x4c2439 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)) & 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  pc = 0x4c243d; continue;
 }
 0x4c243d => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c2452(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c2452); }
 let mut pc: u32 = 0x4c2452;
 loop { match pc {
 0x4c2452 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x49u32; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x4c246e); f_004c7e00(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c2481); f_004c7340(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c2486(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c2486); }
 let mut pc: u32 = 0x4c2486;
 loop { match pc {
 0x4c2486 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  pc = 0x4c248e; continue;
 }
 0x4c248e => {
  { cpu.sub32(cpu.r32(0x4fed4cu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4c24a6; continue; }
  pc = 0x4c2497; continue;
 }
 0x4c2497 => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.edi)) as u32; cpu.eax = v; }
  { let v = 0x8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c24a2); f_004c7e7b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c24b5; continue;
 }
 0x4c24a6 => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.edi)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4feb40u32); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x8u32; cpu.eax = v; }
  pc = 0x4c24b5; continue;
 }
 0x4c24b5 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c24bc; continue; }
  pc = 0x4c24b9; continue;
 }
 0x4c24b9 => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x4c248e; continue;
 }
 0x4c24bc => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.edi)) as u32; cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.esi, 0x2du32); }
  { let v: u32 = cpu.esi; cpu.ebp = v; }
  if cpu.zf { pc = 0x4c24cc; continue; }
  pc = 0x4c24c7; continue;
 }
 0x4c24c7 => {
  { cpu.sub32(cpu.esi, 0x2bu32); }
  if !cpu.zf { pc = 0x4c24d0; continue; }
  pc = 0x4c24cc; continue;
 }
 0x4c24cc => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.edi)) as u32; cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x4c24d0; continue;
 }
 0x4c24d0 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x4c24d2; continue;
 }
 0x4c24d2 => {
  { cpu.sub32(cpu.r32(0x4fed4cu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4c24e7; continue; }
  pc = 0x4c24db; continue;
 }
 0x4c24db => {
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c24e3); f_004c7e7b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c24f2; continue;
 }
 0x4c24e7 => {
  { let v: u32 = cpu.r32(0x4feb40u32); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x4u32; cpu.eax = v; }
  pc = 0x4c24f2; continue;
 }
 0x4c24f2 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c2503; continue; }
  pc = 0x4c24f6; continue;
 }
 0x4c24f6 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.ebx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.ebx = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.edi)) as u32; cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x4c24d2; continue;
 }
 0x4c2503 => {
  { cpu.sub32(cpu.ebp, 0x2du32); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  if !cpu.zf { pc = 0x4c250c; continue; }
  pc = 0x4c250a; continue;
 }
 0x4c250a => {
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  pc = 0x4c250c; continue;
 }
 0x4c250c => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c2511(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c2511); }
 let mut pc: u32 = 0x4c2511;
 loop { match pc {
 0x4c2511 => {
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x4c251a); f_004c2486(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c2530(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c2530); }
 let mut pc: u32 = 0x4c2530;
 loop { match pc {
 0x4c2520 => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c2530 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.esp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 8u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.and32(cpu.edx, 0x3u32); }
  if cpu.zf { pc = 0x4c255b; continue; }
  pc = 0x4c2548; continue;
 }
 0x4c2548 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { cpu.sub8((cpu.ecx as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x4c2520; continue; }
  pc = 0x4c254f; continue;
 }
 0x4c254f => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x4c25a4; continue; }
  pc = 0x4c2553; continue;
 }
 0x4c2553 => {
  { cpu.and32(cpu.edx, 0x3u32); }
  if !cpu.zf { pc = 0x4c2548; continue; }
  pc = 0x4c255b; continue;
 }
 0x4c255b => {
  { let v: u32 = cpu.ebx | cpu.eax; cpu.ebx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.ebx, 16u32); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ebx | cpu.eax; cpu.ebx = v; }
  pc = 0x4c2566; continue;
 }
 0x4c2566 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = 0x7efefeffu32; cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.ecx ^ cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx ^ 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x4u32); cpu.edx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x81010100u32); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4c25a8; continue; }
  pc = 0x4c258c; continue;
 }
 0x4c258c => {
  { let v: u32 = cpu.and32(cpu.eax, 0x81010100u32); cpu.eax = v; }
  if cpu.zf { pc = 0x4c2566; continue; }
  pc = 0x4c2593; continue;
 }
 0x4c2593 => {
  { let v: u32 = cpu.and32(cpu.eax, 0x1010100u32); cpu.eax = v; }
  if !cpu.zf { pc = 0x4c25a2; continue; }
  pc = 0x4c259a; continue;
 }
 0x4c259a => {
  { let v: u32 = cpu.and32(cpu.esi, 0x80000000u32); cpu.esi = v; }
  if !cpu.zf { pc = 0x4c2566; continue; }
  pc = 0x4c25a2; continue;
 }
 0x4c25a2 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x4c25a4; continue;
 }
 0x4c25a4 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c25a8 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.sub8((cpu.eax as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x4c25e5; continue; }
  pc = 0x4c25af; continue;
 }
 0x4c25af => {
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x4c25a2; continue; }
  pc = 0x4c25b3; continue;
 }
 0x4c25b3 => {
  { cpu.sub8(((cpu.eax >> 8) as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x4c25de; continue; }
  pc = 0x4c25b7; continue;
 }
 0x4c25b7 => {
  { cpu.and8(((cpu.eax >> 8) as u8), ((cpu.eax >> 8) as u8)); }
  if cpu.zf { pc = 0x4c25a2; continue; }
  pc = 0x4c25bb; continue;
 }
 0x4c25bb => {
  { let v: u32 = cpu.shr32(cpu.eax, 16u32); cpu.eax = v; }
  { cpu.sub8((cpu.eax as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x4c25d7; continue; }
  pc = 0x4c25c2; continue;
 }
 0x4c25c2 => {
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x4c25a2; continue; }
  pc = 0x4c25c6; continue;
 }
 0x4c25c6 => {
  { cpu.sub8(((cpu.eax >> 8) as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x4c25d0; continue; }
  pc = 0x4c25ca; continue;
 }
 0x4c25ca => {
  { cpu.and8(((cpu.eax >> 8) as u8), ((cpu.eax >> 8) as u8)); }
  if cpu.zf { pc = 0x4c25a2; continue; }
  pc = 0x4c25ce; continue;
 }
 0x4c25ce => {
  pc = 0x4c2566; continue;
 }
 0x4c25d0 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c25d7 => {
  { let v: u32 = 0xfffffffeu32.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c25de => {
  { let v: u32 = 0xfffffffdu32.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c25e5 => {
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c25ec(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c25ec); }
 let mut pc: u32 = 0x4c25ec;
 loop { match pc {
 0x4c25ec => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  pc = 0x4c25f6; continue;
 }
 0x4c25f6 => {
  { cpu.sub32(cpu.r32(0x4fed4cu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4c260e; continue; }
  pc = 0x4c25ff; continue;
 }
 0x4c25ff => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) as u32; cpu.eax = v; }
  { let v = 0x8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c260a); f_004c7e7b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c261d; continue;
 }
 0x4c260e => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4feb40u32); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x8u32; cpu.eax = v; }
  pc = 0x4c261d; continue;
 }
 0x4c261d => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c2624; continue; }
  pc = 0x4c2621; continue;
 }
 0x4c2621 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x4c25f6; continue;
 }
 0x4c2624 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c262e); f_004c7e00(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c263a); f_004c7f24(cpu);
  { let v = cpu.rf64(0x10u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c2643(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c2643); }
 let mut pc: u32 = 0x4c2643;
 loop { match pc {
 0x4c2643 => {
  { let v = 0x19u32; cpu.push(v); }
  cpu.push(0x4c264a); f_004c4d7b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c264c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c264c); }
 let mut pc: u32 = 0x4c264c;
 loop { match pc {
 0x4c264c => {
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x4c2655); f_004c3027(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x4c2662; continue; }
  pc = 0x4c265a; continue;
 }
 0x4c265a => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c2660); f_004c2f35(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c2662 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c2670(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c2670); }
 let mut pc: u32 = 0x4c2670;
 loop { match pc {
 0x4c2670 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x4c26f3; continue; }
  pc = 0x4c2679; continue;
 }
 0x4c2679 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.and32(cpu.esi, 0x3u32); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  if !cpu.zf { pc = 0x4c2694; continue; }
  pc = 0x4c268d; continue;
 }
 0x4c268d => {
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4c2701; continue; }
  pc = 0x4c2692; continue;
 }
 0x4c2692 => {
  pc = 0x4c26b5; continue;
 }
 0x4c2694 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if cpu.zf { pc = 0x4c26c2; continue; }
  pc = 0x4c269d; continue;
 }
 0x4c269d => {
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x4c26ca; continue; }
  pc = 0x4c26a1; continue;
 }
 0x4c26a1 => {
  { cpu.and32(cpu.esi, 0x3u32); }
  if !cpu.zf { pc = 0x4c2694; continue; }
  pc = 0x4c26a9; continue;
 }
 0x4c26a9 => {
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4c2701; continue; }
  pc = 0x4c26b0; continue;
 }
 0x4c26b0 => {
  { let v: u32 = cpu.and32(cpu.ebx, 0x3u32); cpu.ebx = v; }
  if cpu.zf { pc = 0x4c26c2; continue; }
  pc = 0x4c26b5; continue;
 }
 0x4c26b5 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x4c26ee; continue; }
  pc = 0x4c26bf; continue;
 }
 0x4c26bf => {
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  if !cpu.zf { pc = 0x4c26b5; continue; }
  pc = 0x4c26c2; continue;
 }
 0x4c26c2 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c26ca => {
  { cpu.and32(cpu.edi, 0x3u32); }
  if cpu.zf { pc = 0x4c26e4; continue; }
  pc = 0x4c26d2; continue;
 }
 0x4c26d2 => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if cpu.zf { pc = 0x4c2766; continue; }
  pc = 0x4c26dc; continue;
 }
 0x4c26dc => {
  { cpu.and32(cpu.edi, 0x3u32); }
  if !cpu.zf { pc = 0x4c26d2; continue; }
  pc = 0x4c26e4; continue;
 }
 0x4c26e4 => {
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4c2757; continue; }
  pc = 0x4c26eb; continue;
 }
 0x4c26eb => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x4c26ee; continue;
 }
 0x4c26ee => {
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  if !cpu.zf { pc = 0x4c26eb; continue; }
  pc = 0x4c26f1; continue;
 }
 0x4c26f1 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x4c26f3; continue;
 }
 0x4c26f3 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c26f9 => {
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if cpu.zf { pc = 0x4c26b0; continue; }
  pc = 0x4c2701; continue;
 }
 0x4c2701 => {
  { let v: u32 = 0x7efefeffu32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax ^ cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { cpu.and32(cpu.eax, 0x81010100u32); }
  if cpu.zf { pc = 0x4c26f9; continue; }
  pc = 0x4c271b; continue;
 }
 0x4c271b => {
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x4c274b; continue; }
  pc = 0x4c271f; continue;
 }
 0x4c271f => {
  { cpu.and8(((cpu.edx >> 8) as u8), ((cpu.edx >> 8) as u8)); }
  if cpu.zf { pc = 0x4c2741; continue; }
  pc = 0x4c2723; continue;
 }
 0x4c2723 => {
  { cpu.and32(cpu.edx, 0xff0000u32); }
  if cpu.zf { pc = 0x4c2737; continue; }
  pc = 0x4c272b; continue;
 }
 0x4c272b => {
  { cpu.and32(cpu.edx, 0xff000000u32); }
  if !cpu.zf { pc = 0x4c26f9; continue; }
  pc = 0x4c2733; continue;
 }
 0x4c2733 => {
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x4c274f; continue;
 }
 0x4c2737 => {
  { let v: u32 = cpu.edx & 0xffffu32; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x4c274f; continue;
 }
 0x4c2741 => {
  { let v: u32 = cpu.edx & 0xffu32; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x4c274f; continue;
 }
 0x4c274b => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x4c274f; continue;
 }
 0x4c274f => {
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if cpu.zf { pc = 0x4c2761; continue; }
  pc = 0x4c2757; continue;
 }
 0x4c2757 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x4c2759; continue;
 }
 0x4c2759 => {
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4c2759; continue; }
  pc = 0x4c2761; continue;
 }
 0x4c2761 => {
  { let v: u32 = cpu.and32(cpu.ebx, 0x3u32); cpu.ebx = v; }
  if !cpu.zf { pc = 0x4c26eb; continue; }
  pc = 0x4c2766; continue;
 }
 0x4c2766 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c276e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c276e); }
 let mut pc: u32 = 0x4c276e;
 loop { match pc {
 0x4c276e => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x9b3c30u32), cpu.ebx); }
  if !cpu.zf { pc = 0x4c278c; continue; }
  pc = 0x4c2779; continue;
 }
 0x4c2779 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x41u32); }
  if (cpu.sf != cpu.of) { pc = 0x4c27db; continue; }
  pc = 0x4c2782; continue;
 }
 0x4c2782 => {
  { cpu.sub32(cpu.eax, 0x5au32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4c27db; continue; }
  pc = 0x4c2787; continue;
 }
 0x4c2787 => {
  { let v: u32 = cpu.add32(cpu.eax, 0x20u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c278c => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0xd3f8c8u32; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x4d51d0u32); cpu.push(0x4c279a); cpu.call(t);
  { cpu.sub32(cpu.r32(0xd3f8c4u32), cpu.ebx); }
  { let v: u32 = cpu.r32(0x4d51ccu32); cpu.edi = v; }
  if cpu.zf { pc = 0x4c27b6; continue; }
  pc = 0x4c27a8; continue;
 }
 0x4c27a8 => {
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4c27ab); cpu.call(t);
  { let v = 0x13u32; cpu.push(v); }
  cpu.push(0x4c27b2); f_004c5a9a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x4c27b6; continue;
 }
 0x4c27b6 => {
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x4c27bf); f_004c27dd(cpu);
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x4c27d2; continue; }
  pc = 0x4c27c8; continue;
 }
 0x4c27c8 => {
  { let v = 0x13u32; cpu.push(v); }
  cpu.push(0x4c27cf); f_004c5afb(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c27d5; continue;
 }
 0x4c27d2 => {
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4c27d5); cpu.call(t);
  pc = 0x4c27d5; continue;
 }
 0x4c27d5 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x4c27db; continue;
 }
 0x4c27db => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c27dd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c27dd); }
 let mut pc: u32 = 0x4c27dd;
 loop { match pc {
 0x4c27dd => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { cpu.sub32(cpu.r32(0x9b3c30u32), 0x0u32); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.zf { pc = 0x4c280a; continue; }
  pc = 0x4c27ed; continue;
 }
 0x4c27ed => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x41u32); }
  if (cpu.sf != cpu.of) { pc = 0x4c28a3; continue; }
  pc = 0x4c27f9; continue;
 }
 0x4c27f9 => {
  { cpu.sub32(cpu.eax, 0x5au32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4c28a3; continue; }
  pc = 0x4c2802; continue;
 }
 0x4c2802 => {
  { let v: u32 = cpu.add32(cpu.eax, 0x20u32); cpu.eax = v; }
  pc = 0x4c28a3; continue;
 }
 0x4c280a => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = 0x100u32; cpu.edi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.sub32(cpu.ebx, cpu.edi); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  if (cpu.sf == cpu.of) { pc = 0x4c283e; continue; }
  pc = 0x4c2819; continue;
 }
 0x4c2819 => {
  { cpu.sub32(cpu.r32(0x4fed4cu32), cpu.esi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4c282c; continue; }
  pc = 0x4c2821; continue;
 }
 0x4c2821 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4c2828); f_004c7e7b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c2836; continue;
 }
 0x4c282c => {
  { let v: u32 = cpu.r32(0x4feb40u32); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & cpu.esi; cpu.eax = v; }
  pc = 0x4c2836; continue;
 }
 0x4c2836 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4c283e; continue; }
  pc = 0x4c283a; continue;
 }
 0x4c283a => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  pc = 0x4c28a3; continue;
 }
 0x4c283e => {
  { let v: u32 = cpu.r32(0x4feb40u32); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 8u32); cpu.eax = v; }
  { let v: u32 = (cpu.eax as u8) as u32; cpu.ecx = v; }
  { cpu.and8(cpu.r8(0x1u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(2))), 0x80u8); }
  if cpu.zf { pc = 0x4c2862; continue; }
  pc = 0x4c2853; continue;
 }
 0x4c2853 => {
  { let v: u8 = cpu.r8(0xau32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0xau32.wrapping_add(cpu.ebp), v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x9u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x4c286b; continue;
 }
 0x4c2862 => {
  { let v: u8 = cpu.r8(0x9u32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0x9u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x4c286b; continue;
 }
 0x4c286b => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = 0x3u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x9b3c30u32); cpu.push(v); }
  cpu.push(0x4c2885); f_004c7fa3(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x20u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c283a; continue; }
  pc = 0x4c288c; continue;
 }
 0x4c288c => {
  { cpu.sub32(cpu.eax, cpu.esi); }
  if !cpu.zf { pc = 0x4c2896; continue; }
  pc = 0x4c2890; continue;
 }
 0x4c2890 => {
  { let v: u32 = cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  pc = 0x4c28a3; continue;
 }
 0x4c2896 => {
  { let v: u32 = cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)) as u32; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 8u32); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.ecx); cpu.eax = v; }
  pc = 0x4c28a3; continue;
 }
 0x4c28a3 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c28b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c28b0); }
 let mut pc: u32 = 0x4c28b0;
 loop { match pc {
 0x4c28b0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  if cpu.ecx == 0 { pc = 0x4c28e1; continue; }
  pc = 0x4c28bb; continue;
 }
 0x4c28bb => {
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.ebx); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { cpu.cmps(1, 1); }
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.sub8((cpu.eax as u8), cpu.r8(0xffffffffu32.wrapping_add(cpu.edi))); }
  if (!cpu.cf && !cpu.zf) { pc = 0x4c28df; continue; }
  pc = 0x4c28db; continue;
 }
 0x4c28db => {
  if cpu.zf { pc = 0x4c28e1; continue; }
  pc = 0x4c28dd; continue;
 }
 0x4c28dd => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  pc = 0x4c28df; continue;
 }
 0x4c28df => {
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  pc = 0x4c28e1; continue;
 }
 0x4c28e1 => {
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
pub fn f_004c28e8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c28e8); }
 let mut pc: u32 = 0x4c28e8;
 loop { match pc {
 0x4c28e8 => {
  cpu.push(0x4c28ed); f_004c5953(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.eax), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c28f5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c28f5); }
 let mut pc: u32 = 0x4c28f5;
 loop { match pc {
 0x4c28f5 => {
  cpu.push(0x4c28fa); f_004c5953(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.imul2_32(cpu.ecx, 0x343fdu32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x269ec3u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.shr32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0x7fffu32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c2920(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c2920); }
 let mut pc: u32 = 0x4c2920;
 loop { match pc {
 0x4c2920 => {
  { let v = cpu.ecx; cpu.push(v); }
  { cpu.sub32(cpu.eax, 0x1000u32); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  if cpu.cf { pc = 0x4c2940; continue; }
  pc = 0x4c292c; continue;
 }
 0x4c292c => {
  { let v: u32 = cpu.ecx.wrapping_sub(0x1000u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(0x1000u32); cpu.eax = v; }
  { cpu.and32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.eax); }
  { cpu.sub32(cpu.eax, 0x1000u32); }
  if !cpu.cf { pc = 0x4c292c; continue; }
  pc = 0x4c2940; continue;
 }
 0x4c2940 => {
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { cpu.and32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.eax); }
  { let v: u32 = cpu.ecx; cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c2950(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c2950); }
 let mut pc: u32 = 0x4c2950;
 loop { match pc {
 0x4c2520 => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c2536 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 8u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.and32(cpu.edx, 0x3u32); }
  if cpu.zf { pc = 0x4c255b; continue; }
  pc = 0x4c2548; continue;
 }
 0x4c2548 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { cpu.sub8((cpu.ecx as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x4c2520; continue; }
  pc = 0x4c254f; continue;
 }
 0x4c254f => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x4c25a4; continue; }
  pc = 0x4c2553; continue;
 }
 0x4c2553 => {
  { cpu.and32(cpu.edx, 0x3u32); }
  if !cpu.zf { pc = 0x4c2548; continue; }
  pc = 0x4c255b; continue;
 }
 0x4c255b => {
  { let v: u32 = cpu.ebx | cpu.eax; cpu.ebx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.ebx, 16u32); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ebx | cpu.eax; cpu.ebx = v; }
  pc = 0x4c2566; continue;
 }
 0x4c2566 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = 0x7efefeffu32; cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.ecx ^ cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx ^ 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x4u32); cpu.edx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x81010100u32); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4c25a8; continue; }
  pc = 0x4c258c; continue;
 }
 0x4c258c => {
  { let v: u32 = cpu.and32(cpu.eax, 0x81010100u32); cpu.eax = v; }
  if cpu.zf { pc = 0x4c2566; continue; }
  pc = 0x4c2593; continue;
 }
 0x4c2593 => {
  { let v: u32 = cpu.and32(cpu.eax, 0x1010100u32); cpu.eax = v; }
  if !cpu.zf { pc = 0x4c25a2; continue; }
  pc = 0x4c259a; continue;
 }
 0x4c259a => {
  { let v: u32 = cpu.and32(cpu.esi, 0x80000000u32); cpu.esi = v; }
  if !cpu.zf { pc = 0x4c2566; continue; }
  pc = 0x4c25a2; continue;
 }
 0x4c25a2 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x4c25a4; continue;
 }
 0x4c25a4 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c25a8 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.sub8((cpu.eax as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x4c25e5; continue; }
  pc = 0x4c25af; continue;
 }
 0x4c25af => {
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x4c25a2; continue; }
  pc = 0x4c25b3; continue;
 }
 0x4c25b3 => {
  { cpu.sub8(((cpu.eax >> 8) as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x4c25de; continue; }
  pc = 0x4c25b7; continue;
 }
 0x4c25b7 => {
  { cpu.and8(((cpu.eax >> 8) as u8), ((cpu.eax >> 8) as u8)); }
  if cpu.zf { pc = 0x4c25a2; continue; }
  pc = 0x4c25bb; continue;
 }
 0x4c25bb => {
  { let v: u32 = cpu.shr32(cpu.eax, 16u32); cpu.eax = v; }
  { cpu.sub8((cpu.eax as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x4c25d7; continue; }
  pc = 0x4c25c2; continue;
 }
 0x4c25c2 => {
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x4c25a2; continue; }
  pc = 0x4c25c6; continue;
 }
 0x4c25c6 => {
  { cpu.sub8(((cpu.eax >> 8) as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x4c25d0; continue; }
  pc = 0x4c25ca; continue;
 }
 0x4c25ca => {
  { cpu.and8(((cpu.eax >> 8) as u8), ((cpu.eax >> 8) as u8)); }
  if cpu.zf { pc = 0x4c25a2; continue; }
  pc = 0x4c25ce; continue;
 }
 0x4c25ce => {
  pc = 0x4c2566; continue;
 }
 0x4c25d0 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c25d7 => {
  { let v: u32 = 0xfffffffeu32.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c25de => {
  { let v: u32 = 0xfffffffdu32.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c25e5 => {
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c2950 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x4c29ca; continue; }
  pc = 0x4c2961; continue;
 }
 0x4c2961 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffff00ff) | ((v as u32) << 8); }
  { cpu.and8(((cpu.edx >> 8) as u8), ((cpu.edx >> 8) as u8)); }
  if cpu.zf { pc = 0x4c29b7; continue; }
  pc = 0x4c2968; continue;
 }
 0x4c2968 => {
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub8((cpu.eax as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x4c298a; continue; }
  pc = 0x4c2975; continue;
 }
 0x4c2975 => {
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x4c2984; continue; }
  pc = 0x4c2979; continue;
 }
 0x4c2979 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x4c297c; continue;
 }
 0x4c297c => {
  { cpu.sub8((cpu.eax as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x4c298a; continue; }
  pc = 0x4c2980; continue;
 }
 0x4c2980 => {
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if !cpu.zf { pc = 0x4c2979; continue; }
  pc = 0x4c2984; continue;
 }
 0x4c2984 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c298a => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub8((cpu.eax as u8), ((cpu.edx >> 8) as u8)); }
  if !cpu.zf { pc = 0x4c297c; continue; }
  pc = 0x4c2991; continue;
 }
 0x4c2991 => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.esi); cpu.edi = v; }
  pc = 0x4c2994; continue;
 }
 0x4c2994 => {
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { cpu.and8(((cpu.eax >> 8) as u8), ((cpu.eax >> 8) as u8)); }
  if cpu.zf { pc = 0x4c29c3; continue; }
  pc = 0x4c299b; continue;
 }
 0x4c299b => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.sub8((cpu.eax as u8), ((cpu.eax >> 8) as u8)); }
  if !cpu.zf { pc = 0x4c2968; continue; }
  pc = 0x4c29a4; continue;
 }
 0x4c29a4 => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x4c29c3; continue; }
  pc = 0x4c29ab; continue;
 }
 0x4c29ab => {
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u32 = cpu.ecx.wrapping_add(0x2u32); cpu.ecx = v; }
  { cpu.sub8((cpu.eax as u8), ((cpu.eax >> 8) as u8)); }
  if cpu.zf { pc = 0x4c2994; continue; }
  pc = 0x4c29b5; continue;
 }
 0x4c29b5 => {
  pc = 0x4c2968; continue;
 }
 0x4c29b7 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u8 = (cpu.edx as u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x4c2536; continue;
 }
 0x4c29c3 => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.edi); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c29ca => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c29d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c29d0); }
 let mut pc: u32 = 0x4c29d0;
 loop { match pc {
 0x4c29d0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x4c29d8); f_004c5a9a(cpu);
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x4c29e1); f_004c29f1(cpu);
  { let v = 0xcu32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  cpu.push(0x4c29ea); f_004c5afb(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c29f1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c29f1); }
 let mut pc: u32 = 0x4c29f1;
 loop { match pc {
 0x4c29f1 => {
  { cpu.sub32(cpu.r32(0xd3f8d0u32), 0x0u32); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x9b3b88u32); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  if cpu.zf { pc = 0x4c2a68; continue; }
  pc = 0x4c2a03; continue;
 }
 0x4c2a03 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x4c2a22; continue; }
  pc = 0x4c2a07; continue;
 }
 0x4c2a07 => {
  { cpu.sub32(cpu.r32(0x9b3b90u32), cpu.esi); }
  if cpu.zf { pc = 0x4c2a68; continue; }
  pc = 0x4c2a0f; continue;
 }
 0x4c2a0f => {
  cpu.push(0x4c2a14); f_004c8206(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4c2a68; continue; }
  pc = 0x4c2a18; continue;
 }
 0x4c2a18 => {
  { let v: u32 = cpu.r32(0x9b3b88u32); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x4c2a68; continue; }
  pc = 0x4c2a22; continue;
 }
 0x4c2a22 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x4c2a68; continue; }
  pc = 0x4c2a2a; continue;
 }
 0x4c2a2a => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4c2a30); f_004c7e00(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x4c2a33; continue;
 }
 0x4c2a33 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c2a68; continue; }
  pc = 0x4c2a39; continue;
 }
 0x4c2a39 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c2a3f); f_004c7e00(cpu);
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if (cpu.cf || cpu.zf) { pc = 0x4c2a5b; continue; }
  pc = 0x4c2a44; continue;
 }
 0x4c2a44 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edi.wrapping_mul(1))), 0x3du8); }
  if !cpu.zf { pc = 0x4c2a5b; continue; }
  pc = 0x4c2a4c; continue;
 }
 0x4c2a4c => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c2a54); f_004c81c7(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c2a60; continue; }
  pc = 0x4c2a5b; continue;
 }
 0x4c2a5b => {
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  pc = 0x4c2a33; continue;
 }
 0x4c2a60 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.eax).wrapping_add(cpu.edi.wrapping_mul(1)); cpu.eax = v; }
  pc = 0x4c2a6a; continue;
 }
 0x4c2a68 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4c2a6a; continue;
 }
 0x4c2a6a => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c2a6e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c2a6e); }
 let mut pc: u32 = 0x4c2a6e;
 loop { match pc {
 0x4c2a6e => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = 0x42u32; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x7fffffffu32; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c2a9b); f_004c61af(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  if cpu.sf { pc = 0x4c2aad; continue; }
  pc = 0x4c2aa5; continue;
 }
 0x4c2aa5 => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u8 = cpu.and8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4c2aba; continue;
 }
 0x4c2aad => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x4c2ab8); f_004c6097(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c2aba; continue;
 }
 0x4c2aba => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c2abf(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c2abf); }
 let mut pc: u32 = 0x4c2abf;
 loop { match pc {
 0x4c2abf => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x4fee90u32; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x4c2acf); f_004c835f(cpu);
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c2ad5); f_004c83d4(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c2ae6); f_004c61af(cpu);
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  cpu.push(0x4c2aef); f_004c8461(cpu);
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x4c2af7); f_004c83b1(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x28u32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c2b00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c2b00); }
 let mut pc: u32 = 0x4c2b00;
 loop { match pc {
 0x4c2b00 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c2b0d); f_004c8330(cpu);
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c2b13); f_004c83d4(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c2b24); f_004c61af(cpu);
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  cpu.push(0x4c2b2d); f_004c8461(cpu);
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c2b33); f_004c8382(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c2b3c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c2b3c); }
 let mut pc: u32 = 0x4c2b3c;
 loop { match pc {
 0x4c2b3c => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi | 0xffffffffu32; cpu.edi = v; }
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.esi)), 0x40u8); }
  if cpu.zf { pc = 0x4c2b51; continue; }
  pc = 0x4c2b4b; continue;
 }
 0x4c2b4b => {
  { let v: u32 = cpu.and32(cpu.r32(0xcu32.wrapping_add(cpu.esi)), 0x0u32); cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x4c2b68; continue;
 }
 0x4c2b51 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c2b57); f_004c8330(cpu);
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c2b5d); f_004c2b6d(cpu);
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  cpu.push(0x4c2b65); f_004c8382(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x4c2b68; continue;
 }
 0x4c2b68 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c2b6d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c2b6d); }
 let mut pc: u32 = 0x4c2b6d;
 loop { match pc {
 0x4c2b6d => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi | 0xffffffffu32; cpu.edi = v; }
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.esi)), 0x83u8); }
  if cpu.zf { pc = 0x4c2bb0; continue; }
  pc = 0x4c2b7c; continue;
 }
 0x4c2b7c => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c2b82); f_004c3aff(cpu);
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  cpu.push(0x4c2b8a); f_004c856b(cpu);
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x4c2b92); f_004c848b(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x4c2b9e; continue; }
  pc = 0x4c2b99; continue;
 }
 0x4c2b99 => {
  { let v: u32 = cpu.edi | 0xffffffffu32; cpu.edi = v; }
  pc = 0x4c2bb0; continue;
 }
 0x4c2b9e => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c2bb0; continue; }
  pc = 0x4c2ba5; continue;
 }
 0x4c2ba5 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c2bab); f_004c377e(cpu);
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi)) & 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c2bb0; continue;
 }
 0x4c2bb0 => {
  { let v: u32 = cpu.and32(cpu.r32(0xcu32.wrapping_add(cpu.esi)), 0x0u32); cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c2bb9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c2bb9); }
 let mut pc: u32 = 0x4c2bb9;
 loop { match pc {
 0x4c2bb9 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c2bbf); f_004c8706(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x4c2bc7; continue; }
  pc = 0x4c2bc5; continue;
 }
 0x4c2bc5 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c2bc7 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x4c2bda); f_004c8596(cpu);
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  cpu.push(0x4c2be2); f_004c8382(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c2bea(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c2bea); }
 let mut pc: u32 = 0x4c2bea;
 loop { match pc {
 0x4c2bea => {
  { let v = 0x40u32; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x4c2bf9); f_004c2bb9(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c2c00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c2c00); }
 let mut pc: u32 = 0x4c2c00;
 loop { match pc {
 0x4c2c00 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { cpu.sub32(cpu.edi, cpu.esi); }
  if (cpu.cf || cpu.zf) { pc = 0x4c2c20; continue; }
  pc = 0x4c2c18; continue;
 }
 0x4c2c18 => {
  { cpu.sub32(cpu.edi, cpu.eax); }
  if cpu.cf { pc = 0x4c2d98; continue; }
  pc = 0x4c2c20; continue;
 }
 0x4c2c20 => {
  { cpu.and32(cpu.edi, 0x3u32); }
  if !cpu.zf { pc = 0x4c2c3c; continue; }
  pc = 0x4c2c28; continue;
 }
 0x4c2c28 => {
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx & 0x3u32; cpu.edx = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x4c2c5c; continue; }
  pc = 0x4c2c33; continue;
 }
 0x4c2c33 => {
  { cpu.movs(4, true); }
  pc = cpu.r32(0x4c2d48u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x4c2c3c => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = 0x3u32; cpu.edx = v; }
  { let v: u32 = cpu.sub32(cpu.ecx, 0x4u32); cpu.ecx = v; }
  if cpu.cf { pc = 0x4c2c54; continue; }
  pc = 0x4c2c48; continue;
 }
 0x4c2c48 => {
  { let v: u32 = cpu.eax & 0x3u32; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.eax); cpu.ecx = v; }
  pc = cpu.r32(0x4c2c60u32.wrapping_add(cpu.eax.wrapping_mul(4))); continue;
 }
 0x4c2c54 => {
  pc = cpu.r32(0x4c2d58u32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x4c2c5c => {
  pc = cpu.r32(0x4c2cdcu32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x4c2c70 => {
  { let v: u32 = cpu.edx & cpu.ecx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.esi.wrapping_add(0x3u32); cpu.esi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x3u32); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x4c2c5c; continue; }
  pc = 0x4c2c90; continue;
 }
 0x4c2c90 => {
  { cpu.movs(4, true); }
  pc = cpu.r32(0x4c2d48u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x4c2c9c => {
  { let v: u32 = cpu.edx & cpu.ecx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x2u32); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x4c2c5c; continue; }
  pc = 0x4c2cb6; continue;
 }
 0x4c2cb6 => {
  { cpu.movs(4, true); }
  pc = cpu.r32(0x4c2d48u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x4c2cc0 => {
  { let v: u32 = cpu.edx & cpu.ecx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x4c2c5c; continue; }
  pc = 0x4c2cd0; continue;
 }
 0x4c2cd0 => {
  { cpu.movs(4, true); }
  pc = cpu.r32(0x4c2d48u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x4c2cfc => {
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe4u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x4c2d04; continue;
 }
 0x4c2d04 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x4c2d0c; continue;
 }
 0x4c2d0c => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x4c2d14; continue;
 }
 0x4c2d14 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x4c2d1c; continue;
 }
 0x4c2d1c => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x4c2d24; continue;
 }
 0x4c2d24 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x4c2d2c; continue;
 }
 0x4c2d2c => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.edi, cpu.eax); cpu.edi = v; }
  pc = 0x4c2d3f; continue;
 }
 0x4c2d3f => {
  pc = cpu.r32(0x4c2d48u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x4c2d58 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c2d60 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c2d6c => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c2d80 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c2d98 => {
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.esi = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.edi.wrapping_mul(1)); cpu.edi = v; }
  { cpu.and32(cpu.edi, 0x3u32); }
  if !cpu.zf { pc = 0x4c2dcc; continue; }
  pc = 0x4c2da8; continue;
 }
 0x4c2da8 => {
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx & 0x3u32; cpu.edx = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x4c2dc0; continue; }
  pc = 0x4c2db3; continue;
 }
 0x4c2db3 => {
  { cpu.df = true; }
  { cpu.movs(4, true); }
  { cpu.df = false; }
  pc = cpu.r32(0x4c2ee0u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x4c2dc0 => {
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  pc = cpu.r32(0x4c2e90u32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x4c2dcc => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = 0x3u32; cpu.edx = v; }
  { cpu.sub32(cpu.ecx, 0x4u32); }
  if cpu.cf { pc = 0x4c2de4; continue; }
  pc = 0x4c2dd8; continue;
 }
 0x4c2dd8 => {
  { let v: u32 = cpu.eax & 0x3u32; cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.ecx, cpu.eax); cpu.ecx = v; }
  pc = cpu.r32(0x4c2de8u32.wrapping_add(cpu.eax.wrapping_mul(4))); continue;
 }
 0x4c2de4 => {
  pc = cpu.r32(0x4c2ee0u32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x4c2df8 => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & cpu.ecx; cpu.edx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x4c2dc0; continue; }
  pc = 0x4c2e0a; continue;
 }
 0x4c2e0a => {
  { cpu.df = true; }
  { cpu.movs(4, true); }
  { cpu.df = false; }
  pc = cpu.r32(0x4c2ee0u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x4c2e18 => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & cpu.ecx; cpu.edx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.esi.wrapping_sub(0x2u32); cpu.esi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(0x2u32); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x4c2dc0; continue; }
  pc = 0x4c2e34; continue;
 }
 0x4c2e34 => {
  { cpu.df = true; }
  { cpu.movs(4, true); }
  { cpu.df = false; }
  pc = cpu.r32(0x4c2ee0u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x4c2e40 => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & cpu.ecx; cpu.edx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.esi.wrapping_sub(0x3u32); cpu.esi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(0x3u32); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x4c2dc0; continue; }
  pc = 0x4c2e66; continue;
 }
 0x4c2e66 => {
  { cpu.df = true; }
  { cpu.movs(4, true); }
  { cpu.df = false; }
  pc = cpu.r32(0x4c2ee0u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x4c2e94 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x4c2e9c; continue;
 }
 0x4c2e9c => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x4c2ea4; continue;
 }
 0x4c2ea4 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x4c2eac; continue;
 }
 0x4c2eac => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x4c2eb4; continue;
 }
 0x4c2eb4 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x4c2ebc; continue;
 }
 0x4c2ebc => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x4c2ec4; continue;
 }
 0x4c2ec4 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.edi, cpu.eax); cpu.edi = v; }
  pc = 0x4c2ed7; continue;
 }
 0x4c2ed7 => {
  pc = cpu.r32(0x4c2ee0u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x4c2ef0 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c2ef8 => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c2f08 => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c2f1c => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c2f35(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c2f35); }
 let mut pc: u32 = 0x4c2f35;
 loop { match pc {
 0x4c2f35 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4c2f3e); f_004c5953(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x38u32.wrapping_add(cpu.esi)), 0x0u32); }
  if !cpu.zf { pc = 0x4c2f5a; continue; }
  pc = 0x4c2f46; continue;
 }
 0x4c2f46 => {
  { let v = 0x1au32; cpu.push(v); }
  cpu.push(0x4c2f4d); f_004c3a16(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x38u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x9b3b08u32; cpu.eax = v; }
  if cpu.zf { pc = 0x4c2f5d; continue; }
  pc = 0x4c2f5a; continue;
 }
 0x4c2f5a => {
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  pc = 0x4c2f5d; continue;
 }
 0x4c2f5d => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.ebp = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x4c2f71; continue;
 }
 0x4c2f71 => {
  { let v: u8 = cpu.r8(0x4d6b20u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(1))); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x4d6b37u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ebp.wrapping_mul(1))); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, 0x3u32); }
  if (cpu.sf != cpu.of) { pc = 0x4c2f71; continue; }
  pc = 0x4c2f8b; continue;
 }
 0x4c2f8b => {
  { let v: u8 = 0x20u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u8 = 0x20u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c2f9e); f_004c2fff(cpu);
  { let v: u8 = 0x20u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c2fab); f_004c2fff(cpu);
  { let v: u8 = 0x3au8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c2fb8); f_004c2fff(cpu);
  { let v: u8 = 0x3au8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c2fc4); f_004c2fff(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v = 0x64u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u8 = 0x20u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.edi; cpu.idiv32(v); }
  { let v: u32 = cpu.eax.wrapping_add(0x13u32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x4c2fdd); f_004c2fff(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v = cpu.esi; cpu.idiv32(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x4c2fee); f_004c2fff(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x30u32); cpu.esp = v; }
  { let v: u8 = 0xau8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.and8(cpu.r8(0x1u32.wrapping_add(cpu.eax)), 0x0u8); cpu.w8(0x1u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c2fff(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c2fff); }
 let mut pc: u32 = 0x4c2fff;
 loop { match pc {
 0x4c2fff => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0xau32; cpu.push(v); }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = 0xau32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x30u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.esi; cpu.idiv32(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u8 = cpu.add8((cpu.edx as u8), 0x30u8); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c3027(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c3027); }
 let mut pc: u32 = 0x4c3027;
 loop { match pc {
 0x4c3027 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), 0x0u32); }
  if (cpu.sf == cpu.of) { pc = 0x4c303a; continue; }
  pc = 0x4c3033; continue;
 }
 0x4c3033 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4c314c; continue;
 }
 0x4c303a => {
  cpu.push(0x4c303f); f_004c87ce(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x3f480u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4c30a0; continue; }
  pc = 0x4c3048; continue;
 }
 0x4c3048 => {
  { cpu.sub32(cpu.eax, 0x7ffc0b7fu32); }
  if (cpu.sf == cpu.of) { pc = 0x4c30a0; continue; }
  pc = 0x4c304f; continue;
 }
 0x4c304f => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.r32(0x4ff0f0u32)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c3061); f_004c8d90(cpu);
  { cpu.sub32(cpu.r32(0x4ff0f4u32), 0x0u32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  if cpu.zf { pc = 0x4c314a; continue; }
  pc = 0x4c3071; continue;
 }
 0x4c3071 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c3077); f_004c8a83(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x4c314a; continue; }
  pc = 0x4c3080; continue;
 }
 0x4c3080 => {
  { let v: u32 = cpu.r32(0x4ff0f8u32); cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), cpu.eax); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c3091); f_004c8d90(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  pc = 0x4c314a; continue;
 }
 0x4c30a0 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c30a6); f_004c8d90(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c30ae); f_004c8a83(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x4c30bc; continue; }
  pc = 0x4c30b6; continue;
 }
 0x4c30b6 => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.r32(0x4ff0f8u32)); cpu.eax = v; }
  pc = 0x4c30bc; continue;
 }
 0x4c30bc => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.r32(0x4ff0f0u32)); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x3cu32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v = cpu.edi; cpu.idiv32(v); }
  { cpu.and32(cpu.edx, cpu.edx); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  if (cpu.sf == cpu.of) { pc = 0x4c30db; continue; }
  pc = 0x4c30d4; continue;
 }
 0x4c30d4 => {
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)).wrapping_sub(cpu.ecx); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c30db; continue;
 }
 0x4c30db => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.edi; cpu.idiv32(v); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x4u32.wrapping_add(cpu.esi))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.edi; cpu.idiv32(v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  if (cpu.sf == cpu.of) { pc = 0x4c30fd; continue; }
  pc = 0x4c30f4; continue;
 }
 0x4c30f4 => {
  { let v: u32 = cpu.edx.wrapping_add(0x3cu32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)).wrapping_sub(cpu.ecx); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c30fd; continue;
 }
 0x4c30fd => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = 0x18u32; cpu.push(v); }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x8u32.wrapping_add(cpu.esi))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { cpu.and32(cpu.edx, cpu.edx); }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  if (cpu.sf == cpu.of) { pc = 0x4c311e; continue; }
  pc = 0x4c3116; continue;
 }
 0x4c3116 => {
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)).wrapping_sub(cpu.ecx); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c311e; continue;
 }
 0x4c311e => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = 0x18u32; cpu.push(v); }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4c314f; continue; }
  pc = 0x4c3130; continue;
 }
 0x4c3130 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = 0x7u32; cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)).wrapping_add(cpu.eax); cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x4c3144; continue;
 }
 0x4c3144 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.r32(0x1cu32.wrapping_add(cpu.esi)), cpu.eax); cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  pc = 0x4c314a; continue;
 }
 0x4c314a => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x4c314c; continue;
 }
 0x4c314c => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c314f => {
  if (cpu.sf == cpu.of) { pc = 0x4c314a; continue; }
  pc = 0x4c3151; continue;
 }
 0x4c3151 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = 0x7u32; cpu.push(v); }
  { let v: u32 = 0x7u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(1)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)).wrapping_add(cpu.eax); cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4c3144; continue; }
  pc = 0x4c316e; continue;
 }
 0x4c316e => {
  { let v: u32 = cpu.add32(cpu.eax, 0x1fu32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0x14u32.wrapping_add(cpu.esi))); cpu.w32(0x14u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x16cu32; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0xbu32; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  pc = 0x4c314a; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c3187(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c3187); }
 let mut pc: u32 = 0x4c3187;
 loop { match pc {
 0x4c3187 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xccu32); cpu.esp = v; }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4d51a8u32); cpu.push(0x4c319a); cpu.call(t);
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4d51c0u32); cpu.push(0x4c31a4); cpu.call(t);
  { let v: u16 = cpu.r16(0xffffffeau32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), cpu.r16(0x9b3b3au32)); }
  if !cpu.zf { pc = 0x4c31ec; continue; }
  pc = 0x4c31b1; continue;
 }
 0x4c31b1 => {
  { let v: u16 = cpu.r16(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), cpu.r16(0x9b3b38u32)); }
  if !cpu.zf { pc = 0x4c31ec; continue; }
  pc = 0x4c31be; continue;
 }
 0x4c31be => {
  { let v: u16 = cpu.r16(0xffffffe6u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), cpu.r16(0x9b3b36u32)); }
  if !cpu.zf { pc = 0x4c31ec; continue; }
  pc = 0x4c31cb; continue;
 }
 0x4c31cb => {
  { let v: u16 = cpu.r16(0xffffffe2u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), cpu.r16(0x9b3b32u32)); }
  if !cpu.zf { pc = 0x4c31ec; continue; }
  pc = 0x4c31d8; continue;
 }
 0x4c31d8 => {
  { let v: u16 = cpu.r16(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), cpu.r16(0x9b3b30u32)); }
  if !cpu.zf { pc = 0x4c31ec; continue; }
  pc = 0x4c31e5; continue;
 }
 0x4c31e5 => {
  { let v: u32 = cpu.r32(0x9b3b28u32); cpu.eax = v; }
  pc = 0x4c3231; continue;
 }
 0x4c31ec => {
  { let v: u32 = 0xffffff34u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4d51d4u32); cpu.push(0x4c31f9); cpu.call(t);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x4c3219; continue; }
  pc = 0x4c31fe; continue;
 }
 0x4c31fe => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x4c3215; continue; }
  pc = 0x4c3203; continue;
 }
 0x4c3203 => {
  { cpu.sub16(cpu.r16(0xffffffceu32.wrapping_add(cpu.ebp)), 0x0u16); }
  if cpu.zf { pc = 0x4c3215; continue; }
  pc = 0x4c320a; continue;
 }
 0x4c320a => {
  { cpu.sub32(cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x4c3215; continue; }
  pc = 0x4c3210; continue;
 }
 0x4c3210 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x4c321c; continue;
 }
 0x4c3215 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x4c321c; continue;
 }
 0x4c3219 => {
  { let v: u32 = cpu.eax | 0xffffffffu32; cpu.eax = v; }
  pc = 0x4c321c; continue;
 }
 0x4c321c => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.esi = v; }
  { let v: u32 = 0x9b3b30u32; cpu.edi = v; }
  { cpu.movs(4, false); }
  { cpu.movs(4, false); }
  { cpu.movs(4, false); }
  { cpu.movs(4, false); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x9b3b28u32, v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x4c3231; continue;
 }
 0x4c3231 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r16(0xfffffffcu32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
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
  cpu.push(0x4c3255); f_004c8e9a(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x4c3261; continue; }
  pc = 0x4c325f; continue;
 }
 0x4c325f => {
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x4c3261; continue;
 }
 0x4c3261 => {
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn o_004c3264(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c3264); }
 let mut pc: u32 = 0x4c3264;
 loop { match pc {
 0x4c3264 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.r32(0x0u32.wrapping_add(cpu.fs_base))); }
  if cpu.zf { pc = 0x4c327f; continue; }
  pc = 0x4c3276; continue;
 }
 0x4c3276 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c327c); f_004c1f18(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x4c327f; continue;
 }
 0x4c327f => {
  { cpu.sub32(cpu.esi, 0x0u32); }
  if cpu.zf { pc = 0x4c32b4; continue; }
  pc = 0x4c3284; continue;
 }
 0x4c3284 => {
  { let v: u32 = 0x20u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c328d); f_004c8f5c(cpu);
  { let v: u32 = cpu.or32(cpu.eax, cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x4c32a7; continue; }
  pc = 0x4c3291; continue;
 }
 0x4c3291 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x56433230u32); }
  if !cpu.zf { pc = 0x4c32a7; continue; }
  pc = 0x4c329b; continue;
 }
 0x4c329b => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x4c32b4; continue; }
  pc = 0x4c32a2; continue;
 }
 0x4c32a2 => {
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.eax; cpu.push(0x4c32a5); cpu.call(t);
  pc = 0x4c32b4; continue;
 }
 0x4c32a7 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c32b1); f_004c1f5a(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x4c32b4; continue;
 }
 0x4c32b4 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x4c32be); f_004c1fee(cpu);
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  { let v: u32 = cpu.adc32(cpu.eax, 0x0u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.edx)); cpu.esp = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = cpu.r32(0x14u32.wrapping_add(cpu.edx)); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c32dd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c32dd); }
 let mut pc: u32 = 0x4c32dd;
 loop { match pc {
 0x4c32dd => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x9b3c30u32), cpu.ebx); }
  if !cpu.zf { pc = 0x4c32fb; continue; }
  pc = 0x4c32e8; continue;
 }
 0x4c32e8 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x61u32); }
  if (cpu.sf != cpu.of) { pc = 0x4c334a; continue; }
  pc = 0x4c32f1; continue;
 }
 0x4c32f1 => {
  { cpu.sub32(cpu.eax, 0x7au32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4c334a; continue; }
  pc = 0x4c32f6; continue;
 }
 0x4c32f6 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x20u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c32fb => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0xd3f8c8u32; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x4d51d0u32); cpu.push(0x4c3309); cpu.call(t);
  { cpu.sub32(cpu.r32(0xd3f8c4u32), cpu.ebx); }
  { let v: u32 = cpu.r32(0x4d51ccu32); cpu.edi = v; }
  if cpu.zf { pc = 0x4c3325; continue; }
  pc = 0x4c3317; continue;
 }
 0x4c3317 => {
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4c331a); cpu.call(t);
  { let v = 0x13u32; cpu.push(v); }
  cpu.push(0x4c3321); f_004c5a9a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x4c3325; continue;
 }
 0x4c3325 => {
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x4c332e); f_004c334c(cpu);
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x4c3341; continue; }
  pc = 0x4c3337; continue;
 }
 0x4c3337 => {
  { let v = 0x13u32; cpu.push(v); }
  cpu.push(0x4c333e); f_004c5afb(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c3344; continue;
 }
 0x4c3341 => {
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4c3344); cpu.call(t);
  pc = 0x4c3344; continue;
 }
 0x4c3344 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x4c334a; continue;
 }
 0x4c334a => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c334c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c334c); }
 let mut pc: u32 = 0x4c334c;
 loop { match pc {
 0x4c334c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { cpu.sub32(cpu.r32(0x9b3c30u32), 0x0u32); }
  { let v = cpu.ebx; cpu.push(v); }
  if !cpu.zf { pc = 0x4c3377; continue; }
  pc = 0x4c335a; continue;
 }
 0x4c335a => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x61u32); }
  if (cpu.sf != cpu.of) { pc = 0x4c3415; continue; }
  pc = 0x4c3366; continue;
 }
 0x4c3366 => {
  { cpu.sub32(cpu.eax, 0x7au32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4c3415; continue; }
  pc = 0x4c336f; continue;
 }
 0x4c336f => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x20u32); cpu.eax = v; }
  pc = 0x4c3415; continue;
 }
 0x4c3377 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0x100u32); }
  if (cpu.sf == cpu.of) { pc = 0x4c33aa; continue; }
  pc = 0x4c3382; continue;
 }
 0x4c3382 => {
  { cpu.sub32(cpu.r32(0x4fed4cu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4c3397; continue; }
  pc = 0x4c338b; continue;
 }
 0x4c338b => {
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4c3393); f_004c7e7b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c33a2; continue;
 }
 0x4c3397 => {
  { let v: u32 = cpu.r32(0x4feb40u32); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x2u32; cpu.eax = v; }
  pc = 0x4c33a2; continue;
 }
 0x4c33a2 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4c33aa; continue; }
  pc = 0x4c33a6; continue;
 }
 0x4c33a6 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  pc = 0x4c3415; continue;
 }
 0x4c33aa => {
  { let v: u32 = cpu.r32(0x4feb40u32); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 8u32); cpu.eax = v; }
  { let v: u32 = (cpu.eax as u8) as u32; cpu.ecx = v; }
  { cpu.and8(cpu.r8(0x1u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(2))), 0x80u8); }
  if cpu.zf { pc = 0x4c33cd; continue; }
  pc = 0x4c33bf; continue;
 }
 0x4c33bf => {
  { let v: u8 = cpu.r8(0xau32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0xau32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x9u32.wrapping_add(cpu.ebp), v); }
  { let v = 0x2u32; cpu.push(v); }
  pc = 0x4c33d6; continue;
 }
 0x4c33cd => {
  { let v: u8 = cpu.r8(0x9u32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0x9u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v = 0x1u32; cpu.push(v); }
  pc = 0x4c33d6; continue;
 }
 0x4c33d6 => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x3u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x200u32; cpu.push(v); }
  { let v = cpu.r32(0x9b3c30u32); cpu.push(v); }
  cpu.push(0x4c33f6); f_004c7fa3(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x20u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c33a6; continue; }
  pc = 0x4c33fd; continue;
 }
 0x4c33fd => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x4c3408; continue; }
  pc = 0x4c3402; continue;
 }
 0x4c3402 => {
  { let v: u32 = cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  pc = 0x4c3415; continue;
 }
 0x4c3408 => {
  { let v: u32 = cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)) as u32; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 8u32); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.ecx); cpu.eax = v; }
  pc = 0x4c3415; continue;
 }
 0x4c3415 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c3418(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c3418); }
 let mut pc: u32 = 0x4c3418;
 loop { match pc {
 0x4c3418 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.esp; cpu.w32(0x10u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x56433230u32; cpu.w32(0x20u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x24u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.edx), v); }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x4c3455; continue; }
  pc = 0x4c344c; continue;
 }
 0x4c344c => {
  { let v: u32 = 0xffffffffu32; cpu.w32(0x1cu32.wrapping_add(cpu.edx), v); }
  pc = 0x4c3490; continue;
 }
 0x4c3455 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.or32(cpu.ecx, cpu.ecx); cpu.ecx = v; }
  if cpu.zf { pc = 0x4c3467; continue; }
  pc = 0x4c345d; continue;
 }
 0x4c345d => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4c346f; continue; }
  pc = 0x4c3467; continue;
 }
 0x4c3467 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.edx), v); }
  pc = 0x4c3490; continue;
 }
 0x4c346f => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if cpu.zf { pc = 0x4c3490; continue; }
  pc = 0x4c3479; continue;
 }
 0x4c3479 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.esi = v; }
  { let v: u32 = 0x28u32.wrapping_add(cpu.edx); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, 0x6u32); }
  if (cpu.cf || cpu.zf) { pc = 0x4c348c; continue; }
  pc = 0x4c3487; continue;
 }
 0x4c3487 => {
  { let v: u32 = 0x6u32; cpu.ecx = v; }
  pc = 0x4c348c; continue;
 }
 0x4c348c => {
  { cpu.movs(4, true); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x4c3490; continue;
 }
 0x4c3490 => {
  { let v: u32 = cpu.sub32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c3493(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c3493); }
 let mut pc: u32 = 0x4c3493;
 loop { match pc {
 0x4c3493 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { cpu.sub32(cpu.ebx, 0x4u32); }
  if cpu.zf { pc = 0x4c34c3; continue; }
  pc = 0x4c34a8; continue;
 }
 0x4c34a8 => {
  { cpu.sub32(cpu.edi, 0x2u32); }
  if cpu.cf { pc = 0x4c34be; continue; }
  pc = 0x4c34ad; continue;
 }
 0x4c34ad => {
  { cpu.sub32(cpu.edi, 0x7fffffffu32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x4c34be; continue; }
  pc = 0x4c34b5; continue;
 }
 0x4c34b5 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x4c34c3; continue; }
  pc = 0x4c34b9; continue;
 }
 0x4c34b9 => {
  { cpu.sub32(cpu.ebx, 0x40u32); }
  if cpu.zf { pc = 0x4c34c3; continue; }
  pc = 0x4c34be; continue;
 }
 0x4c34be => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x4c353e; continue;
 }
 0x4c34c3 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.edi & 0xfffffffeu32; cpu.edi = v; }
  cpu.push(0x4c34d0); f_004c8330(cpu);
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c34d6); f_004c3aff(cpu);
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c34dc); f_004c856b(cpu);
  { let v: u16 = cpu.r16(0xcu32.wrapping_add(cpu.esi)) & 0xc2f3u16; cpu.w16(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and8((cpu.ebx as u8), 0x4u8); }
  if cpu.zf { pc = 0x4c34fb; continue; }
  pc = 0x4c34ed; continue;
 }
 0x4c34ed => {
  { let v: u32 = cpu.ecx | 0x4u32; cpu.ecx = v; }
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x4c3527; continue;
 }
 0x4c34fb => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4c3521; continue; }
  pc = 0x4c3502; continue;
 }
 0x4c3502 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4c3508); f_004c3a16(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4c3519; continue; }
  pc = 0x4c350d; continue;
 }
 0x4c350d => {
  { let v: u32 = cpu.inc32(cpu.r32(0x9b3c4cu32)); cpu.w32(0x9b3c4cu32, v); }
  { let v: u32 = cpu.or32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c3533; continue;
 }
 0x4c3519 => {
  { let v: u16 = cpu.r16(0xcu32.wrapping_add(cpu.esi)) | 0x408u16; cpu.w16(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x4c3527; continue;
 }
 0x4c3521 => {
  { let v: u8 = ((cpu.ecx >> 8) as u8) | 0x5u8; cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x4c3527; continue;
 }
 0x4c3527 => {
  { let v: u32 = cpu.and32(cpu.r32(0x4u32.wrapping_add(cpu.esi)), 0x0u32); cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x18u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x4c3533; continue;
 }
 0x4c3533 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c3539); f_004c8382(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x4c353e; continue;
 }
 0x4c353e => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c3542(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c3542); }
 let mut pc: u32 = 0x4c3542;
 loop { match pc {
 0x4c3542 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c354e); f_004c8330(cpu);
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c355c); f_004c356e(cpu);
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  cpu.push(0x4c3566); f_004c8382(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c356e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c356e); }
 let mut pc: u32 = 0x4c356e;
 loop { match pc {
 0x4c356e => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and8((cpu.eax as u8), 0x83u8); }
  if cpu.zf { pc = 0x4c35ea; continue; }
  pc = 0x4c357b; continue;
 }
 0x4c357b => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x4c358d; continue; }
  pc = 0x4c3583; continue;
 }
 0x4c3583 => {
  { cpu.sub32(cpu.edi, 0x1u32); }
  if cpu.zf { pc = 0x4c358d; continue; }
  pc = 0x4c3588; continue;
 }
 0x4c3588 => {
  { cpu.sub32(cpu.edi, 0x2u32); }
  if !cpu.zf { pc = 0x4c35ea; continue; }
  pc = 0x4c358d; continue;
 }
 0x4c358d => {
  { let v: u8 = (cpu.eax as u8) & 0xefu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub32(cpu.edi, 0x1u32); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  if !cpu.zf { pc = 0x4c35a4; continue; }
  pc = 0x4c3597; continue;
 }
 0x4c3597 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c359d); f_004c361d(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)).wrapping_add(cpu.eax); cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x4c35a4; continue;
 }
 0x4c35a4 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c35aa); f_004c3aff(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and8((cpu.eax as u8), 0x80u8); }
  if cpu.zf { pc = 0x4c35b9; continue; }
  pc = 0x4c35b2; continue;
 }
 0x4c35b2 => {
  { let v: u8 = (cpu.eax as u8) & 0xfcu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x4c35cd; continue;
 }
 0x4c35b9 => {
  { cpu.and8((cpu.eax as u8), 0x1u8); }
  if cpu.zf { pc = 0x4c35cd; continue; }
  pc = 0x4c35bd; continue;
 }
 0x4c35bd => {
  { cpu.and8((cpu.eax as u8), 0x8u8); }
  if cpu.zf { pc = 0x4c35cd; continue; }
  pc = 0x4c35c1; continue;
 }
 0x4c35c1 => {
  { cpu.and8(((cpu.eax >> 8) as u8), 0x4u8); }
  if !cpu.zf { pc = 0x4c35cd; continue; }
  pc = 0x4c35c6; continue;
 }
 0x4c35c6 => {
  { let v: u32 = 0x200u32; cpu.w32(0x18u32.wrapping_add(cpu.esi), v); }
  pc = 0x4c35cd; continue;
 }
 0x4c35cd => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x4c35da); f_004c8fc1(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u8 = (!cpu.zf) as u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  pc = 0x4c35f8; continue;
 }
 0x4c35ea => {
  cpu.push(0x4c35ef); f_004c3da3(cpu);
  { let v: u32 = 0x16u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x4c35f8; continue;
 }
 0x4c35f8 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c35fb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c35fb); }
 let mut pc: u32 = 0x4c35fb;
 loop { match pc {
 0x4c35fb => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c3607); f_004c8330(cpu);
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c360d); f_004c361d(cpu);
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  cpu.push(0x4c3615); f_004c8382(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c361d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c361d); }
 let mut pc: u32 = 0x4c361d;
 loop { match pc {
 0x4c361d => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.edi)), cpu.ebx); }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  if (cpu.sf == cpu.of) { pc = 0x4c3639; continue; }
  pc = 0x4c3636; continue;
 }
 0x4c3636 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  pc = 0x4c3639; continue;
 }
 0x4c3639 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c3642); f_004c8fc1(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  if (cpu.sf != cpu.of) { pc = 0x4c36ab; continue; }
  pc = 0x4c364c; continue;
 }
 0x4c364c => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.and16((cpu.ecx as u16), 0x108u16); }
  if !cpu.zf { pc = 0x4c365e; continue; }
  pc = 0x4c3656; continue;
 }
 0x4c3656 => {
  { let v: u32 = cpu.sub32(cpu.eax, cpu.r32(0x4u32.wrapping_add(cpu.edi))); cpu.eax = v; }
  pc = 0x4c3779; continue;
 }
 0x4c365e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebx.wrapping_sub(cpu.edx); cpu.ebx = v; }
  { cpu.and8((cpu.ecx as u8), 0x3u8); }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x4c369b; continue; }
  pc = 0x4c366f; continue;
 }
 0x4c366f => {
  { let v: u32 = cpu.esi; cpu.ebx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ebx, 5u32); cpu.ebx = v; }
  { let v: u32 = cpu.ecx & 0x1fu32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xd3e7a0u32.wrapping_add(cpu.ebx.wrapping_mul(4))); cpu.ebx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(8)); cpu.ecx = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.ebx).wrapping_add(cpu.ecx.wrapping_mul(4))), 0x80u8); }
  if cpu.zf { pc = 0x4c36b3; continue; }
  pc = 0x4c368a; continue;
 }
 0x4c368a => {
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  pc = 0x4c368c; continue;
 }
 0x4c368c => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if !cpu.cf { pc = 0x4c36b3; continue; }
  pc = 0x4c3690; continue;
 }
 0x4c3690 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), 0xau8); }
  if !cpu.zf { pc = 0x4c3698; continue; }
  pc = 0x4c3695; continue;
 }
 0x4c3695 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c3698; continue;
 }
 0x4c3698 => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  pc = 0x4c368c; continue;
 }
 0x4c369b => {
  { cpu.and8((cpu.ecx as u8), 0x80u8); }
  if !cpu.zf { pc = 0x4c36b3; continue; }
  pc = 0x4c36a0; continue;
 }
 0x4c36a0 => {
  cpu.push(0x4c36a5); f_004c3da3(cpu);
  { let v: u32 = 0x16u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4c36ab; continue;
 }
 0x4c36ab => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x4c3779; continue;
 }
 0x4c36b3 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x4c36c1; continue; }
  pc = 0x4c36b9; continue;
 }
 0x4c36b9 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x4c3779; continue;
 }
 0x4c36c1 => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.edi)), 0x1u8); }
  if cpu.zf { pc = 0x4c3771; continue; }
  pc = 0x4c36cb; continue;
 }
 0x4c36cb => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x4c36da; continue; }
  pc = 0x4c36d2; continue;
 }
 0x4c36d2 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)) & cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c3771; continue;
 }
 0x4c36da => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 5u32); cpu.eax = v; }
  { let v: u32 = 0xd3e7a0u32.wrapping_add(cpu.eax.wrapping_mul(4)); cpu.ebx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 2u32); cpu.esi = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1))), 0x80u8); }
  if cpu.zf { pc = 0x4c376b; continue; }
  pc = 0x4c3701; continue;
 }
 0x4c3701 => {
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c370d); f_004c8fc1(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); }
  if !cpu.zf { pc = 0x4c3732; continue; }
  pc = 0x4c3715; continue;
 }
 0x4c3715 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  pc = 0x4c371d; continue;
 }
 0x4c371d => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.cf { pc = 0x4c372c; continue; }
  pc = 0x4c3721; continue;
 }
 0x4c3721 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0xau8); }
  if !cpu.zf { pc = 0x4c3729; continue; }
  pc = 0x4c3726; continue;
 }
 0x4c3726 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x8u32.wrapping_add(cpu.ebp))); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c3729; continue;
 }
 0x4c3729 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x4c371d; continue;
 }
 0x4c372c => {
  { cpu.and8(cpu.r8(0xdu32.wrapping_add(cpu.edi)), 0x20u8); }
  pc = 0x4c3766; continue;
 }
 0x4c3732 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c373f); f_004c8fc1(cpu);
  { let v: u32 = 0x200u32; cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), cpu.eax); }
  if (!cpu.cf && !cpu.zf) { pc = 0x4c3759; continue; }
  pc = 0x4c374c; continue;
 }
 0x4c374c => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.and8((cpu.ecx as u8), 0x8u8); }
  if cpu.zf { pc = 0x4c3759; continue; }
  pc = 0x4c3754; continue;
 }
 0x4c3754 => {
  { cpu.and8(((cpu.ecx >> 8) as u8), 0x4u8); }
  if cpu.zf { pc = 0x4c375c; continue; }
  pc = 0x4c3759; continue;
 }
 0x4c3759 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  pc = 0x4c375c; continue;
 }
 0x4c375c => {
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1))), 0x4u8); }
  pc = 0x4c3766; continue;
 }
 0x4c3766 => {
  if cpu.zf { pc = 0x4c376b; continue; }
  pc = 0x4c3768; continue;
 }
 0x4c3768 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x8u32.wrapping_add(cpu.ebp))); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c376b; continue;
 }
 0x4c376b => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)).wrapping_sub(cpu.eax); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c3771; continue;
 }
 0x4c3771 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.ecx); cpu.eax = v; }
  pc = 0x4c3779; continue;
 }
 0x4c3779 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c377e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c377e); }
 let mut pc: u32 = 0x4c377e;
 loop { match pc {
 0x4c377e => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x4c37c4; continue; }
  pc = 0x4c3787; continue;
 }
 0x4c3787 => {
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x4c378e); f_004c5a9a(cpu);
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c3794); f_004c92cf(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x4c37ad; continue; }
  pc = 0x4c379a; continue;
 }
 0x4c379a => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c37a1); f_004c92fa(cpu);
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x4c37a8); f_004c5afb(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c37ad => {
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x4c37b4); f_004c5afb(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0xd3e780u32); cpu.push(v); }
  let t = cpu.r32(0x4d50bcu32); cpu.push(0x4c37c4); cpu.call(t);
  pc = 0x4c37c4; continue;
 }
 0x4c37c4 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c37c6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c37c6); }
 let mut pc: u32 = 0x4c37c6;
 loop { match pc {
 0x4c37c6 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c37d2); f_004c8330(cpu);
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c37e3); f_004c37f5(cpu);
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  cpu.push(0x4c37ed); f_004c8382(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c37f5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c37f5); }
 let mut pc: u32 = 0x4c37f5;
 loop { match pc {
 0x4c37f5 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.imul2_32(cpu.edi, cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi; cpu.ebx = v; }
  if !cpu.zf { pc = 0x4c3819; continue; }
  pc = 0x4c3812; continue;
 }
 0x4c3812 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4c38e6; continue;
 }
 0x4c3819 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { cpu.and16(cpu.r16(0xcu32.wrapping_add(cpu.esi)), 0x10cu16); }
  if cpu.zf { pc = 0x4c382c; continue; }
  pc = 0x4c3824; continue;
 }
 0x4c3824 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c3833; continue;
 }
 0x4c382c => {
  { let v: u32 = 0x1000u32; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c3833; continue;
 }
 0x4c3833 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x108u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x4c3867; continue; }
  pc = 0x4c383e; continue;
 }
 0x4c383e => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c3867; continue; }
  pc = 0x4c3845; continue;
 }
 0x4c3845 => {
  { cpu.sub32(cpu.ebx, cpu.eax); }
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  if cpu.cf { pc = 0x4c384d; continue; }
  pc = 0x4c384b; continue;
 }
 0x4c384b => {
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x4c384d; continue;
 }
 0x4c384d => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x4c3858); f_004c9fc0(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)).wrapping_sub(cpu.edi); cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)).wrapping_add(cpu.edi); cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ebx.wrapping_sub(cpu.edi); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)).wrapping_add(cpu.edi); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c38ad; continue;
 }
 0x4c3867 => {
  { cpu.sub32(cpu.ebx, cpu.r32(0x14u32.wrapping_add(cpu.ebp))); }
  if cpu.cf { pc = 0x4c38b2; continue; }
  pc = 0x4c386c; continue;
 }
 0x4c386c => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x4c387b; continue; }
  pc = 0x4c3870; continue;
 }
 0x4c3870 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c3876); f_004c3aff(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4c38f4; continue; }
  pc = 0x4c387b; continue;
 }
 0x4c387b => {
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x4c388e; continue; }
  pc = 0x4c3881; continue;
 }
 0x4c3881 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.div32(v); }
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.edx); cpu.edi = v; }
  pc = 0x4c3890; continue;
 }
 0x4c388e => {
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  pc = 0x4c3890; continue;
 }
 0x4c3890 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x4c389c); f_004c9dd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x4c38eb; continue; }
  pc = 0x4c38a4; continue;
 }
 0x4c38a4 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)).wrapping_add(cpu.eax); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx.wrapping_sub(cpu.eax); cpu.ebx = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.cf { pc = 0x4c38eb; continue; }
  pc = 0x4c38ad; continue;
 }
 0x4c38ad => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  pc = 0x4c38db; continue;
 }
 0x4c38b2 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) as i8 as i32 as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c38bf); f_004c6097(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x4c38f4; continue; }
  pc = 0x4c38c6; continue;
 }
 0x4c38c6 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x8u32.wrapping_add(cpu.ebp))); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4c38db; continue; }
  pc = 0x4c38d4; continue;
 }
 0x4c38d4 => {
  { let v: u32 = 0x1u32; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c38db; continue;
 }
 0x4c38db => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { pc = 0x4c3833; continue; }
  pc = 0x4c38e3; continue;
 }
 0x4c38e3 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x4c38e6; continue;
 }
 0x4c38e6 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c38eb => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)) | 0x20u32; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x4c38f6; continue;
 }
 0x4c38f4 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x4c38f6; continue;
 }
 0x4c38f6 => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.div32(v); }
  pc = 0x4c38e6; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c38ff(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c38ff); }
 let mut pc: u32 = 0x4c38ff;
 loop { match pc {
 0x4c38ff => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c390b); f_004c8330(cpu);
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c391c); f_004c392e(cpu);
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  cpu.push(0x4c3926); f_004c8382(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c392e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c392e); }
 let mut pc: u32 = 0x4c392e;
 loop { match pc {
 0x4c392e => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.imul2_32(cpu.edi, cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = cpu.edi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x4c3952; continue; }
  pc = 0x4c394b; continue;
 }
 0x4c394b => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4c39fb; continue;
 }
 0x4c3952 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { cpu.and16(cpu.r16(0xcu32.wrapping_add(cpu.esi)), 0x10cu16); }
  if cpu.zf { pc = 0x4c3965; continue; }
  pc = 0x4c395d; continue;
 }
 0x4c395d => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c3971; continue;
 }
 0x4c3965 => {
  { let v: u32 = 0x1000u32; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c3971; continue;
 }
 0x4c396e => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  pc = 0x4c3971; continue;
 }
 0x4c3971 => {
  { cpu.and16(cpu.r16(0xcu32.wrapping_add(cpu.esi)), 0x10cu16); }
  if cpu.zf { pc = 0x4c39a3; continue; }
  pc = 0x4c3979; continue;
 }
 0x4c3979 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c39a3; continue; }
  pc = 0x4c3980; continue;
 }
 0x4c3980 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  if cpu.cf { pc = 0x4c3988; continue; }
  pc = 0x4c3986; continue;
 }
 0x4c3986 => {
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x4c3988; continue;
 }
 0x4c3988 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4c3991); f_004c9fc0(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)).wrapping_sub(cpu.edi); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)).wrapping_sub(cpu.edi); cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)).wrapping_add(cpu.edi); cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ebx.wrapping_add(cpu.edi); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  pc = 0x4c39ee; continue;
 }
 0x4c39a3 => {
  { cpu.sub32(cpu.ecx, cpu.r32(0x14u32.wrapping_add(cpu.ebp))); }
  if cpu.cf { pc = 0x4c39d6; continue; }
  pc = 0x4c39a8; continue;
 }
 0x4c39a8 => {
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  if cpu.zf { pc = 0x4c39b9; continue; }
  pc = 0x4c39b0; continue;
 }
 0x4c39b0 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.div32(v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  pc = 0x4c39b9; continue;
 }
 0x4c39b9 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x4c39c3); f_004ca3d1(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c3a00; continue; }
  pc = 0x4c39ca; continue;
 }
 0x4c39ca => {
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x4c3a06; continue; }
  pc = 0x4c39cf; continue;
 }
 0x4c39cf => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)).wrapping_sub(cpu.eax); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx.wrapping_add(cpu.eax); cpu.ebx = v; }
  pc = 0x4c39ee; continue;
 }
 0x4c39d6 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c39dc); f_004ca2f5(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x4c3a0a; continue; }
  pc = 0x4c39e2; continue;
 }
 0x4c39e2 => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0x8u32.wrapping_add(cpu.ebp))); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c39ee; continue;
 }
 0x4c39ee => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x4c396e; continue; }
  pc = 0x4c39f8; continue;
 }
 0x4c39f8 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x4c39fb; continue;
 }
 0x4c39fb => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c3a00 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)) | 0x10u32; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x4c3a0a; continue;
 }
 0x4c3a06 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)) | 0x20u32; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x4c3a0a; continue;
 }
 0x4c3a0a => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.r32(0x8u32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.div32(v); }
  pc = 0x4c39fb; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c3a16(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c3a16); }
 let mut pc: u32 = 0x4c3a16;
 loop { match pc {
 0x4c3a16 => {
  { let v = cpu.r32(0x9b3d3cu32); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x4c3a25); f_004c3a28(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c3a28(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c3a28); }
 let mut pc: u32 = 0x4c3a28;
 loop { match pc {
 0x4c3a28 => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.esp)), 0xffffffe0u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x4c3a51; continue; }
  pc = 0x4c3a2f; continue;
 }
 0x4c3a2f => {
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x4c3a38); f_004c3a54(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4c3a53; continue; }
  pc = 0x4c3a3d; continue;
 }
 0x4c3a3d => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esp)), cpu.eax); }
  if cpu.zf { pc = 0x4c3a53; continue; }
  pc = 0x4c3a43; continue;
 }
 0x4c3a43 => {
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x4c3a4c); f_004ca60f(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4c3a2f; continue; }
  pc = 0x4c3a51; continue;
 }
 0x4c3a51 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4c3a53; continue;
 }
 0x4c3a53 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c3a54(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c3a54); }
 let mut pc: u32 = 0x4c3a54;
 loop { match pc {
 0x4c3a54 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.r32(0x4ff1d0u32)); }
  { let v = cpu.edi; cpu.push(v); }
  if (!cpu.cf && !cpu.zf) { pc = 0x4c3a83; continue; }
  pc = 0x4c3a62; continue;
 }
 0x4c3a62 => {
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x4c3a69); f_004c5a9a(cpu);
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c3a6f); f_004c9625(cpu);
  { let v = 0x9u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  cpu.push(0x4c3a78); f_004c5afb(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x4c3a83; continue; }
  pc = 0x4c3a7f; continue;
 }
 0x4c3a7f => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x4c3a9f; continue;
 }
 0x4c3a83 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x4c3a8a; continue; }
  pc = 0x4c3a87; continue;
 }
 0x4c3a87 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x4c3a8a; continue;
 }
 0x4c3a8a => {
  { let v: u32 = cpu.esi.wrapping_add(0xfu32); cpu.esi = v; }
  { let v: u32 = cpu.and32(cpu.esi, 0xfffffff0u32); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0xd3e780u32); cpu.push(v); }
  let t = cpu.r32(0x4d50b8u32); cpu.push(0x4c3a9f); cpu.call(t);
  pc = 0x4c3a9f; continue;
 }
 0x4c3a9f => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c3aa2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c3aa2); }
 let mut pc: u32 = 0x4c3aa2;
 loop { match pc {
 0x4c3aa2 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x4c3ab4; continue; }
  pc = 0x4c3aab; continue;
 }
 0x4c3aab => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c3ab1); f_004c3b64(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c3ab4 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c3abb); f_004c8330(cpu);
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c3ac1); f_004c3ad1(cpu);
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  cpu.push(0x4c3ac9); f_004c8382(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c3ad1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c3ad1); }
 let mut pc: u32 = 0x4c3ad1;
 loop { match pc {
 0x4c3ad1 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c3adc); f_004c3aff(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x4c3ae6; continue; }
  pc = 0x4c3ae1; continue;
 }
 0x4c3ae1 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c3ae6 => {
  { cpu.and8(cpu.r8(0xdu32.wrapping_add(cpu.esi)), 0x40u8); }
  if cpu.zf { pc = 0x4c3afb; continue; }
  pc = 0x4c3aec; continue;
 }
 0x4c3aec => {
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x4c3af4); f_004ca62a(cpu);
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c3afb => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c3aff(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c3aff); }
 let mut pc: u32 = 0x4c3aff;
 loop { match pc {
 0x4c3aff => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.sub8((cpu.ecx as u8), 0x2u8); }
  if !cpu.zf { pc = 0x4c3b4c; continue; }
  pc = 0x4c3b15; continue;
 }
 0x4c3b15 => {
  { cpu.and16((cpu.eax as u16), 0x108u16); }
  if cpu.zf { pc = 0x4c3b4c; continue; }
  pc = 0x4c3b1b; continue;
 }
 0x4c3b1b => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4c3b4c; continue; }
  pc = 0x4c3b26; continue;
 }
 0x4c3b26 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x4c3b30); f_004c9dd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if !cpu.zf { pc = 0x4c3b45; continue; }
  pc = 0x4c3b37; continue;
 }
 0x4c3b37 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and8((cpu.eax as u8), 0x80u8); }
  if cpu.zf { pc = 0x4c3b4c; continue; }
  pc = 0x4c3b3e; continue;
 }
 0x4c3b3e => {
  { let v: u8 = (cpu.eax as u8) & 0xfdu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x4c3b4c; continue;
 }
 0x4c3b45 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)) | 0x20u32; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx | 0xffffffffu32; cpu.ebx = v; }
  pc = 0x4c3b4c; continue;
 }
 0x4c3b4c => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.r32(0x4u32.wrapping_add(cpu.esi)), 0x0u32); cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c3b5b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c3b5b); }
 let mut pc: u32 = 0x4c3b5b;
 loop { match pc {
 0x4c3b5b => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x4c3b62); f_004c3b64(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c3b64(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c3b64); }
 let mut pc: u32 = 0x4c3b64;
 loop { match pc {
 0x4c3b64 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  cpu.push(0x4c3b72); f_004c5a9a(cpu);
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0xd3f8c0u32), cpu.esi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4c3bf1; continue; }
  pc = 0x4c3b7d; continue;
 }
 0x4c3b7d => {
  { let v: u32 = cpu.r32(0xd3e8a4u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c3be8; continue; }
  pc = 0x4c3b89; continue;
 }
 0x4c3b89 => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.eax)), 0x83u8); }
  if cpu.zf { pc = 0x4c3be8; continue; }
  pc = 0x4c3b8f; continue;
 }
 0x4c3b8f => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c3b96); f_004c835f(cpu);
  { let v: u32 = cpu.r32(0xd3e8a4u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and8((cpu.ecx as u8), 0x83u8); }
  if cpu.zf { pc = 0x4c3bd8; continue; }
  pc = 0x4c3ba8; continue;
 }
 0x4c3ba8 => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.esp)), 0x1u32); }
  if !cpu.zf { pc = 0x4c3bbe; continue; }
  pc = 0x4c3baf; continue;
 }
 0x4c3baf => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c3bb5); f_004c3ad1(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x4c3bd8; continue; }
  pc = 0x4c3bbb; continue;
 }
 0x4c3bbb => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x4c3bd8; continue;
 }
 0x4c3bbe => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.esp)), 0x0u32); }
  if !cpu.zf { pc = 0x4c3bd8; continue; }
  pc = 0x4c3bc5; continue;
 }
 0x4c3bc5 => {
  { cpu.and8((cpu.ecx as u8), 0x2u8); }
  if cpu.zf { pc = 0x4c3bd8; continue; }
  pc = 0x4c3bca; continue;
 }
 0x4c3bca => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c3bd0); f_004c3ad1(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4c3bd8; continue; }
  pc = 0x4c3bd6; continue;
 }
 0x4c3bd6 => {
  { let v: u32 = cpu.edi | cpu.eax; cpu.edi = v; }
  pc = 0x4c3bd8; continue;
 }
 0x4c3bd8 => {
  { let v: u32 = cpu.r32(0xd3e8a4u32); cpu.eax = v; }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c3be6); f_004c83b1(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c3be8; continue;
 }
 0x4c3be8 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.r32(0xd3f8c0u32)); }
  if (cpu.sf != cpu.of) { pc = 0x4c3b7d; continue; }
  pc = 0x4c3bf1; continue;
 }
 0x4c3bf1 => {
  { let v = 0x2u32; cpu.push(v); }
  cpu.push(0x4c3bf8); f_004c5afb(cpu);
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.esp)), 0x1u32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  if cpu.zf { pc = 0x4c3c04; continue; }
  pc = 0x4c3c02; continue;
 }
 0x4c3c02 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x4c3c04; continue;
 }
 0x4c3c04 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c3c10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c3c10); }
 let mut pc: u32 = 0x4c3c10;
 loop { match pc {
 0x4c3c10 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = 0x9b3c28u32; cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.eax)), 0x0u32); }
  if !cpu.zf { pc = 0x4c3c63; continue; }
  pc = 0x4c3c28; continue;
 }
 0x4c3c28 => {
  { let v: u8 = 0xffu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edi; cpu.edi = v; }
  pc = 0x4c3c2c; continue;
 }
 0x4c3c2c => {
  { let v: u8 = cpu.or8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x4c3c5e; continue; }
  pc = 0x4c3c30; continue;
 }
 0x4c3c30 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub8(((cpu.eax >> 8) as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x4c3c2c; continue; }
  pc = 0x4c3c3a; continue;
 }
 0x4c3c3a => {
  { let v: u8 = (cpu.eax as u8).wrapping_sub(0x41u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0x1au8); }
  { let v: u8 = cpu.sbb8((cpu.ecx as u8), (cpu.ecx as u8)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8) & 0x20u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add((cpu.ecx as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x41u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let a = (cpu.eax as u8); let b = ((cpu.eax >> 8) as u8); { let v: u8 = b; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; } { let v: u8 = a; cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); } }
  { let v: u8 = (cpu.eax as u8).wrapping_sub(0x41u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0x1au8); }
  { let v: u8 = cpu.sbb8((cpu.ecx as u8), (cpu.ecx as u8)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8) & 0x20u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add((cpu.ecx as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x41u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), ((cpu.eax >> 8) as u8)); }
  if cpu.zf { pc = 0x4c3c2c; continue; }
  pc = 0x4c3c5a; continue;
 }
 0x4c3c5a => {
  { let v: u8 = cpu.sbb8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.sbb8((cpu.eax as u8), 0xffu8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x4c3c5e; continue;
 }
 0x4c3c5e => {
  { let v: u32 = (cpu.eax as u8) as i8 as i32 as u32; cpu.eax = v; }
  pc = 0x4c3cdb; continue;
 }
 0x4c3c63 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xd3f8c8u32)); cpu.w32(0xd3f8c8u32, v); }
  { cpu.sub32(cpu.r32(0xd3f8c4u32), 0x0u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4c3c77; continue; }
  pc = 0x4c3c73; continue;
 }
 0x4c3c73 => {
  { let v = 0x0u32; cpu.push(v); }
  pc = 0x4c3c8c; continue;
 }
 0x4c3c77 => {
  { let v: u32 = cpu.dec32(cpu.r32(0xd3f8c8u32)); cpu.w32(0xd3f8c8u32, v); }
  { let v = 0x13u32; cpu.push(v); }
  cpu.push(0x4c3c85); f_004c5a9a(cpu);
  { let v: u32 = 0x1u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  pc = 0x4c3c8c; continue;
 }
 0x4c3c8c => {
  { let v: u32 = 0xffu32; cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  {  }
  pc = 0x4c3c94; continue;
 }
 0x4c3c94 => {
  { let v: u8 = cpu.or8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x4c3cbf; continue; }
  pc = 0x4c3c98; continue;
 }
 0x4c3c98 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub8((cpu.eax as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x4c3c94; continue; }
  pc = 0x4c3ca2; continue;
 }
 0x4c3ca2 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4c3ca9); f_004c27dd(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  cpu.push(0x4c3cb3); f_004c27dd(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub8((cpu.ebx as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x4c3c94; continue; }
  pc = 0x4c3cba; continue;
 }
 0x4c3cba => {
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x4c3cbf; continue;
 }
 0x4c3cbf => {
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x4c3ccf; continue; }
  pc = 0x4c3cc6; continue;
 }
 0x4c3cc6 => {
  { let v: u32 = cpu.dec32(cpu.r32(0xd3f8c8u32)); cpu.w32(0xd3f8c8u32, v); }
  pc = 0x4c3cd9; continue;
 }
 0x4c3ccf => {
  { let v = 0x13u32; cpu.push(v); }
  cpu.push(0x4c3cd6); f_004c5afb(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x4c3cd9; continue;
 }
 0x4c3cd9 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  pc = 0x4c3cdb; continue;
 }
 0x4c3cdb => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c3ce0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c3ce0); }
 let mut pc: u32 = 0x4c3ce0;
 loop { match pc {
 0x4c3ce0 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c3ce6); f_004c5953(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x24u32.wrapping_add(cpu.esi)), 0x0u32); }
  if !cpu.zf { pc = 0x4c3d07; continue; }
  pc = 0x4c3cee; continue;
 }
 0x4c3cee => {
  { let v = 0x86u32; cpu.push(v); }
  cpu.push(0x4c3cf8); f_004c3a16(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.esi), v); }
  if !cpu.zf { pc = 0x4c3d07; continue; }
  pc = 0x4c3d00; continue;
 }
 0x4c3d00 => {
  { let v: u32 = 0x9b3b40u32; cpu.esi = v; }
  pc = 0x4c3d0a; continue;
 }
 0x4c3d07 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  pc = 0x4c3d0a; continue;
 }
 0x4c3d0a => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4ff290u32); cpu.eax = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x4c3d1d; continue; }
  pc = 0x4c3d17; continue;
 }
 0x4c3d17 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x4c3d1d; continue; }
  pc = 0x4c3d1b; continue;
 }
 0x4c3d1b => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  pc = 0x4c3d1d; continue;
 }
 0x4c3d1d => {
  { let v = cpu.r32(0x4ff1e0u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c3d2a); f_004ca6c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c3d30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c3d30); }
 let mut pc: u32 = 0x4c3d30;
 loop { match pc {
 0x4c3d30 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c3d36); f_004c3dac(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x4fe770u32; cpu.eax = v; }
  pc = 0x4c3d43; continue;
 }
 0x4c3d43 => {
  { cpu.sub32(cpu.ecx, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x4c3d69; continue; }
  pc = 0x4c3d47; continue;
 }
 0x4c3d47 => {
  { let v: u32 = cpu.eax.wrapping_add(0x8u32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.eax, 0x4fe8d8u32); }
  if (cpu.sf != cpu.of) { pc = 0x4c3d43; continue; }
  pc = 0x4c3d52; continue;
 }
 0x4c3d52 => {
  { cpu.sub32(cpu.ecx, 0x13u32); }
  if cpu.cf { pc = 0x4c3d79; continue; }
  pc = 0x4c3d57; continue;
 }
 0x4c3d57 => {
  { cpu.sub32(cpu.ecx, 0x24u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x4c3d79; continue; }
  pc = 0x4c3d5c; continue;
 }
 0x4c3d5c => {
  cpu.push(0x4c3d61); f_004c3da3(cpu);
  { let v: u32 = 0xdu32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c3d69 => {
  cpu.push(0x4c3d6e); f_004c3da3(cpu);
  { let v: u32 = cpu.r32(0x4fe774u32.wrapping_add(cpu.esi.wrapping_mul(8))); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c3d79 => {
  { cpu.sub32(cpu.ecx, 0xbcu32); }
  if cpu.cf { pc = 0x4c3d96; continue; }
  pc = 0x4c3d81; continue;
 }
 0x4c3d81 => {
  { cpu.sub32(cpu.ecx, 0xcau32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x4c3d96; continue; }
  pc = 0x4c3d89; continue;
 }
 0x4c3d89 => {
  cpu.push(0x4c3d8e); f_004c3da3(cpu);
  { let v: u32 = 0x8u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c3d96 => {
  cpu.push(0x4c3d9b); f_004c3da3(cpu);
  { let v: u32 = 0x16u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c3da3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c3da3); }
 let mut pc: u32 = 0x4c3da3;
 loop { match pc {
 0x4c3da3 => {
  cpu.push(0x4c3da8); f_004c5953(cpu);
  { let v: u32 = cpu.add32(cpu.eax, 0x8u32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c3dac(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c3dac); }
 let mut pc: u32 = 0x4c3dac;
 loop { match pc {
 0x4c3dac => {
  cpu.push(0x4c3db1); f_004c5953(cpu);
  { let v: u32 = cpu.add32(cpu.eax, 0xcu32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c3db5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c3db5); }
 let mut pc: u32 = 0x4c3db5;
 loop { match pc {
 0x4c3db5 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x108u32); cpu.esp = v; }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4d519cu32); cpu.push(0x4c3dc7); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c3e29; continue; }
  pc = 0x4c3dcb; continue;
 }
 0x4c3dcb => {
  { let v: u32 = 0xfffffef8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x105u32; cpu.push(v); }
  let t = cpu.r32(0x4d51a0u32); cpu.push(0x4c3ddd); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c3e29; continue; }
  pc = 0x4c3de1; continue;
 }
 0x4c3de1 => {
  { let v: u8 = cpu.r8(0xfffffef8u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0x5cu8); }
  if cpu.zf { pc = 0x4c3def; continue; }
  pc = 0x4c3deb; continue;
 }
 0x4c3deb => {
  { cpu.sub8((cpu.eax as u8), 0x2fu8); }
  if !cpu.zf { pc = 0x4c3df7; continue; }
  pc = 0x4c3def; continue;
 }
 0x4c3def => {
  { cpu.sub8((cpu.eax as u8), cpu.r8(0xfffffef9u32.wrapping_add(cpu.ebp))); }
  if cpu.zf { pc = 0x4c3e25; continue; }
  pc = 0x4c3df7; continue;
 }
 0x4c3df7 => {
  { let v: u32 = (cpu.eax as u8) as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u8 = 0x3du8; cpu.w8(0x8u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x4c3e04); f_004ca7b0(cpu);
  { let v: u8 = cpu.r8(0xbu32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0xbu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x9u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = 0xfffffef8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u8 = 0x3au8; cpu.w8(0xau32.wrapping_add(cpu.ebp), v); }
  let t = cpu.r32(0x4d51c4u32); cpu.push(0x4c3e21); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c3e29; continue; }
  pc = 0x4c3e25; continue;
 }
 0x4c3e25 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c3e29 => {
  let t = cpu.r32(0x4d50acu32); cpu.push(0x4c3e2f); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c3e35); f_004c3d30(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c3e3b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c3e3b); }
 let mut pc: u32 = 0x4c3e3b;
 loop { match pc {
 0x4c3e3b => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x4c3e43); f_004c5a9a(cpu);
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x4c3e52); f_004c3e62(cpu);
  { let v = 0xcu32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  cpu.push(0x4c3e5b); f_004c5afb(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c3e62(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c3e62); }
 let mut pc: u32 = 0x4c3e62;
 loop { match pc {
 0x4c3e62 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x108u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x4c3ec7; continue; }
  pc = 0x4c3e73; continue;
 }
 0x4c3e73 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4c3e79); f_004c3f37(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4c3e99; continue; }
  pc = 0x4c3e7e; continue;
 }
 0x4c3e7e => {
  cpu.push(0x4c3e83); f_004c3dac(cpu);
  { let v: u32 = 0xfu32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x4c3e8e); f_004c3da3(cpu);
  { let v: u32 = 0xdu32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4c3e94; continue;
 }
 0x4c3e94 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4c3e96; continue;
 }
 0x4c3e96 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c3e99 => {
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u8 = cpu.r8(0xbu32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0xbu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffef8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u8 = (cpu.ebx as u8).wrapping_add(0x40u8); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v = 0x104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0x3au8; cpu.w8(0x9u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0x2eu8; cpu.w8(0xau32.wrapping_add(cpu.ebp), v); }
  let t = cpu.r32(0x4d51a4u32); cpu.push(0x4c3ec5); cpu.call(t);
  pc = 0x4c3ed9; continue;
 }
 0x4c3ec7 => {
  { let v: u32 = 0xfffffef8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x104u32; cpu.push(v); }
  let t = cpu.r32(0x4d51a0u32); cpu.push(0x4c3ed9); cpu.call(t);
  pc = 0x4c3ed9; continue;
 }
 0x4c3ed9 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c3e94; continue; }
  pc = 0x4c3edd; continue;
 }
 0x4c3edd => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x104u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x4c3e94; continue; }
  pc = 0x4c3ee5; continue;
 }
 0x4c3ee5 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x4c3f0e; continue; }
  pc = 0x4c3eec; continue;
 }
 0x4c3eec => {
  { cpu.sub32(cpu.eax, cpu.r32(0x10u32.wrapping_add(cpu.ebp))); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4c3ef4; continue; }
  pc = 0x4c3ef1; continue;
 }
 0x4c3ef1 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x4c3ef4; continue;
 }
 0x4c3ef4 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c3efa); f_004c3a16(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x4c3f23; continue; }
  pc = 0x4c3f01; continue;
 }
 0x4c3f01 => {
  cpu.push(0x4c3f06); f_004c3da3(cpu);
  { let v: u32 = 0xcu32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4c3e94; continue;
 }
 0x4c3f0e => {
  { cpu.sub32(cpu.eax, cpu.r32(0x10u32.wrapping_add(cpu.ebp))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4c3f23; continue; }
  pc = 0x4c3f13; continue;
 }
 0x4c3f13 => {
  cpu.push(0x4c3f18); f_004c3da3(cpu);
  { let v: u32 = 0x22u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4c3e94; continue;
 }
 0x4c3f23 => {
  { let v: u32 = 0xfffffef8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x4c3f30); f_004ca6c0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c3e96; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c3f37(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c3f37); }
 let mut pc: u32 = 0x4c3f37;
 loop { match pc {
 0x4c3f37 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c3f65; continue; }
  pc = 0x4c3f41; continue;
 }
 0x4c3f41 => {
  { let v: u8 = cpu.r8(0xbu32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0xbu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x40u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u8 = 0x3au8; cpu.w8(0x9u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0x5cu8; cpu.w8(0xau32.wrapping_add(cpu.ebp), v); }
  let t = cpu.r32(0x4d50f0u32); cpu.push(0x4c3f5c); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c3f6a; continue; }
  pc = 0x4c3f60; continue;
 }
 0x4c3f60 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.zf { pc = 0x4c3f6a; continue; }
  pc = 0x4c3f65; continue;
 }
 0x4c3f65 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c3f6a => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c3f6e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c3f6e); }
 let mut pc: u32 = 0x4c3f6e;
 loop { match pc {
 0x4c3f6e => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xf8u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.sub32(cpu.esi, 0x2u32); }
  if cpu.cf { pc = 0x4c40bd; continue; }
  pc = 0x4c3f86; continue;
 }
 0x4c3f86 => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x4c40bd; continue; }
  pc = 0x4c3f90; continue;
 }
 0x4c3f90 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.imul2_32(cpu.esi, cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = 0xffffff80u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xffffff08u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.ebx); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c3fad; continue;
 }
 0x4c3fad => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v = cpu.edi; cpu.div32(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x8u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x4c3fed; continue; }
  pc = 0x4c3fbe; continue;
 }
 0x4c3fbe => {
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4c3fc9); f_004c40c2(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x4c3fcc; continue;
 }
 0x4c3fcc => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)).wrapping_sub(0x4u32); cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)).wrapping_sub(0x4u32); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if (cpu.sf != cpu.of) { pc = 0x4c40bd; continue; }
  pc = 0x4c3fe1; continue;
 }
 0x4c3fe1 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  pc = 0x4c3fad; continue;
 }
 0x4c3fed => {
  { let v: u32 = cpu.shr32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, cpu.edi); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c3ffc); f_004c4110(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi.wrapping_add(cpu.esi); cpu.edi = v; }
  pc = 0x4c4004; continue;
 }
 0x4c4004 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  if (!cpu.cf && !cpu.zf) { pc = 0x4c401c; continue; }
  pc = 0x4c4011; continue;
 }
 0x4c4011 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(0x4c4016); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4c4004; continue; }
  pc = 0x4c401c; continue;
 }
 0x4c401c => {
  { let v: u32 = cpu.edi.wrapping_sub(cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if (cpu.cf || cpu.zf) { pc = 0x4c402e; continue; }
  pc = 0x4c4023; continue;
 }
 0x4c4023 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(0x4c4028); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if (cpu.sf == cpu.of) { pc = 0x4c401c; continue; }
  pc = 0x4c402e; continue;
 }
 0x4c402e => {
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { cpu.sub32(cpu.edi, cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); }
  { let v = cpu.edi; cpu.push(v); }
  if cpu.cf { pc = 0x4c4044; continue; }
  pc = 0x4c4037; continue;
 }
 0x4c4037 => {
  { let v = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c403f); f_004c4110(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x4c4004; continue;
 }
 0x4c4044 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4c404a); f_004c4110(cpu);
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.ebx); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.ecx, cpu.edx); }
  if (cpu.sf != cpu.of) { pc = 0x4c408d; continue; }
  pc = 0x4c405d; continue;
 }
 0x4c405d => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.ecx.wrapping_mul(1)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.edi); }
  if !cpu.cf { pc = 0x4c407e; continue; }
  pc = 0x4c4067; continue;
 }
 0x4c4067 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)).wrapping_add(0x4u32); cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)).wrapping_add(0x4u32); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x4c407e; continue;
 }
 0x4c407e => {
  { cpu.sub32(cpu.eax, cpu.esi); }
  if !cpu.cf { pc = 0x4c3fcc; continue; }
  pc = 0x4c4086; continue;
 }
 0x4c4086 => {
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x4c3fad; continue;
 }
 0x4c408d => {
  { cpu.sub32(cpu.eax, cpu.esi); }
  if !cpu.cf { pc = 0x4c40a6; continue; }
  pc = 0x4c4091; continue;
 }
 0x4c4091 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)).wrapping_add(0x4u32); cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)).wrapping_add(0x4u32); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4c40a6; continue;
 }
 0x4c40a6 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ebx); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if !cpu.cf { pc = 0x4c3fcc; continue; }
  pc = 0x4c40b3; continue;
 }
 0x4c40b3 => {
  { let v: u32 = cpu.edi.wrapping_sub(cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  pc = 0x4c3fad; continue;
 }
 0x4c40bd => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c40c2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c40c2); }
 let mut pc: u32 = 0x4c40c2;
 loop { match pc {
 0x4c40c2 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (cpu.cf || cpu.zf) { pc = 0x4c410d; continue; }
  pc = 0x4c40d0; continue;
 }
 0x4c40d0 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c40da; continue;
 }
 0x4c40da => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  pc = 0x4c40e0; continue;
 }
 0x4c40e0 => {
  { cpu.sub32(cpu.esi, cpu.edi); }
  if (!cpu.cf && !cpu.zf) { pc = 0x4c40f6; continue; }
  pc = 0x4c40e4; continue;
 }
 0x4c40e4 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(0x4c40e9); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4c40f1; continue; }
  pc = 0x4c40ef; continue;
 }
 0x4c40ef => {
  { let v: u32 = cpu.esi; cpu.ebx = v; }
  pc = 0x4c40f1; continue;
 }
 0x4c40f1 => {
  { let v: u32 = cpu.esi.wrapping_add(cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.esi = v; }
  pc = 0x4c40e0; continue;
 }
 0x4c40f6 => {
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4c4100); f_004c4110(cpu);
  { let v: u32 = cpu.edi.wrapping_sub(cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x8u32.wrapping_add(cpu.ebp))); }
  if (!cpu.cf && !cpu.zf) { pc = 0x4c40da; continue; }
  pc = 0x4c410b; continue;
 }
 0x4c410b => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x4c410d; continue;
 }
 0x4c410d => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c4110(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c4110); }
 let mut pc: u32 = 0x4c4110;
 loop { match pc {
 0x4c4110 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  { let v = cpu.esi; cpu.push(v); }
  if cpu.zf { pc = 0x4c413a; continue; }
  pc = 0x4c411d; continue;
 }
 0x4c411d => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x4c413a; continue; }
  pc = 0x4c4128; continue;
 }
 0x4c4128 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x1u32.wrapping_add(cpu.edx); cpu.esi = v; }
  pc = 0x4c412c; continue;
 }
 0x4c412c => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  if !cpu.zf { pc = 0x4c412c; continue; }
  pc = 0x4c4139; continue;
 }
 0x4c4139 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x4c413a; continue;
 }
 0x4c413a => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c413c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c413c); }
 let mut pc: u32 = 0x4c413c;
 loop { match pc {
 0x4c413c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x140u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0xfffffec0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4d5194u32); cpu.push(0x4c4157); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.sub32(cpu.edi, 0xffffffffu32); }
  if !cpu.zf { pc = 0x4c41a0; continue; }
  pc = 0x4c415e; continue;
 }
 0x4c415e => {
  let t = cpu.r32(0x4d50acu32); cpu.push(0x4c4164); cpu.call(t);
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.cf { pc = 0x4c417a; continue; }
  pc = 0x4c416b; continue;
 }
 0x4c416b => {
  { cpu.sub32(cpu.eax, 0x3u32); }
  if (cpu.cf || cpu.zf) { pc = 0x4c4197; continue; }
  pc = 0x4c4170; continue;
 }
 0x4c4170 => {
  { cpu.sub32(cpu.eax, 0x8u32); }
  if cpu.zf { pc = 0x4c418a; continue; }
  pc = 0x4c4175; continue;
 }
 0x4c4175 => {
  { cpu.sub32(cpu.eax, 0x12u32); }
  if cpu.zf { pc = 0x4c4197; continue; }
  pc = 0x4c417a; continue;
 }
 0x4c417a => {
  cpu.push(0x4c417f); f_004c3da3(cpu);
  { let v: u32 = 0x16u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4c4185; continue;
 }
 0x4c4185 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x4c4205; continue;
 }
 0x4c418a => {
  cpu.push(0x4c418f); f_004c3da3(cpu);
  { let v: u32 = 0xcu32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4c4185; continue;
 }
 0x4c4197 => {
  cpu.push(0x4c419c); f_004c3da3(cpu);
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4c4185; continue;
 }
 0x4c41a0 => {
  { let v: u32 = cpu.r32(0xfffffec0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_sub(0x80u32); cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax & cpu.r32(0xfffffec0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0xfffffec4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c41c6); f_004c42f1(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0xfffffeccu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c41d5); f_004c42f1(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0xfffffed4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c41e4); f_004c42f1(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xfffffee0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0xfffffeecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x14u32); cpu.esi = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c4200); f_004ca6c0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x4c4205; continue;
 }
 0x4c4205 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c4155(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c4155); }
 let mut pc: u32 = 0x4c4155;
 loop { match pc {
 0x4c4155 => {
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u8 = cpu.add8(cpu.r8(0xffff83f8u32.wrapping_add(cpu.ebx)), (cpu.ecx as u8)); cpu.w8(0xffff83f8u32.wrapping_add(cpu.ebx), v); }
  if !cpu.zf { pc = 0x4c41a0; continue; }
  pc = 0x4c415e; continue;
 }
 0x4c415e => {
  let t = cpu.r32(0x4d50acu32); cpu.push(0x4c4164); cpu.call(t);
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.cf { pc = 0x4c417a; continue; }
  pc = 0x4c416b; continue;
 }
 0x4c416b => {
  { cpu.sub32(cpu.eax, 0x3u32); }
  if (cpu.cf || cpu.zf) { pc = 0x4c4197; continue; }
  pc = 0x4c4170; continue;
 }
 0x4c4170 => {
  { cpu.sub32(cpu.eax, 0x8u32); }
  if cpu.zf { pc = 0x4c418a; continue; }
  pc = 0x4c4175; continue;
 }
 0x4c4175 => {
  { cpu.sub32(cpu.eax, 0x12u32); }
  if cpu.zf { pc = 0x4c4197; continue; }
  pc = 0x4c417a; continue;
 }
 0x4c417a => {
  cpu.push(0x4c417f); f_004c3da3(cpu);
  { let v: u32 = 0x16u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4c4185; continue;
 }
 0x4c4185 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x4c4205; continue;
 }
 0x4c418a => {
  cpu.push(0x4c418f); f_004c3da3(cpu);
  { let v: u32 = 0xcu32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4c4185; continue;
 }
 0x4c4197 => {
  cpu.push(0x4c419c); f_004c3da3(cpu);
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4c4185; continue;
 }
 0x4c41a0 => {
  { let v: u32 = cpu.r32(0xfffffec0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_sub(0x80u32); cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax & cpu.r32(0xfffffec0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0xfffffec4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c41c6); f_004c42f1(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0xfffffeccu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c41d5); f_004c42f1(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0xfffffed4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c41e4); f_004c42f1(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xfffffee0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0xfffffeecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x14u32); cpu.esi = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c4200); f_004ca6c0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x4c4205; continue;
 }
 0x4c4205 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c4209(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c4209); }
 let mut pc: u32 = 0x4c4209;
 loop { match pc {
 0x4c4209 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x140u32); cpu.esp = v; }
  { let v: u32 = 0xfffffec0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4d5190u32); cpu.push(0x4c4223); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4c4269; continue; }
  pc = 0x4c4227; continue;
 }
 0x4c4227 => {
  let t = cpu.r32(0x4d50acu32); cpu.push(0x4c422d); cpu.call(t);
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.cf { pc = 0x4c4243; continue; }
  pc = 0x4c4234; continue;
 }
 0x4c4234 => {
  { cpu.sub32(cpu.eax, 0x3u32); }
  if (cpu.cf || cpu.zf) { pc = 0x4c4260; continue; }
  pc = 0x4c4239; continue;
 }
 0x4c4239 => {
  { cpu.sub32(cpu.eax, 0x8u32); }
  if cpu.zf { pc = 0x4c4253; continue; }
  pc = 0x4c423e; continue;
 }
 0x4c423e => {
  { cpu.sub32(cpu.eax, 0x12u32); }
  if cpu.zf { pc = 0x4c4260; continue; }
  pc = 0x4c4243; continue;
 }
 0x4c4243 => {
  cpu.push(0x4c4248); f_004c3da3(cpu);
  { let v: u32 = 0x16u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4c424e; continue;
 }
 0x4c424e => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x4c42ce; continue;
 }
 0x4c4253 => {
  cpu.push(0x4c4258); f_004c3da3(cpu);
  { let v: u32 = 0xcu32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4c424e; continue;
 }
 0x4c4260 => {
  cpu.push(0x4c4265); f_004c3da3(cpu);
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4c424e; continue;
 }
 0x4c4269 => {
  { let v: u32 = cpu.r32(0xfffffec0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_sub(0x80u32); cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax & cpu.r32(0xfffffec0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0xfffffec4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c428f); f_004c42f1(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0xfffffeccu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c429e); f_004c42f1(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0xfffffed4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c42ad); f_004c42f1(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xfffffee0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0xfffffeecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x14u32); cpu.esi = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c42c9); f_004ca6c0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4c42ce; continue;
 }
 0x4c42ce => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c42d1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c42d1); }
 let mut pc: u32 = 0x4c42d1;
 loop { match pc {
 0x4c42d1 => {
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.push(v); }
  let t = cpu.r32(0x4d5198u32); cpu.push(0x4c42db); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4c42ee; continue; }
  pc = 0x4c42df; continue;
 }
 0x4c42df => {
  cpu.push(0x4c42e4); f_004c3da3(cpu);
  { let v: u32 = 0x16u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c42ee => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c42f1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c42f1); }
 let mut pc: u32 = 0x4c42f1;
 loop { match pc {
 0x4c42f1 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x0u32); }
  if !cpu.zf { pc = 0x4c4305; continue; }
  pc = 0x4c42ff; continue;
 }
 0x4c42ff => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.eax)), 0x0u32); }
  if cpu.zf { pc = 0x4c4350; continue; }
  pc = 0x4c4305; continue;
 }
 0x4c4305 => {
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4d5184u32); cpu.push(0x4c4310); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c4350; continue; }
  pc = 0x4c4314; continue;
 }
 0x4c4314 => {
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4d5188u32); cpu.push(0x4c4322); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c4350; continue; }
  pc = 0x4c4326; continue;
 }
 0x4c4326 => {
  { let v: u32 = cpu.r16(0xfffffff4u32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r16(0xfffffff2u32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r16(0xfffffff0u32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r16(0xffffffeeu32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r16(0xffffffeau32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r16(0xffffffe8u32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c434b); f_004c8e9a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x1cu32); cpu.esp = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c4350 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c4355(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c4355); }
 let mut pc: u32 = 0x4c4355;
 loop { match pc {
 0x4c4355 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x104u32); cpu.esp = v; }
  { let v: u32 = 0xfffffefcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x104u32; cpu.push(v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  let t = cpu.r32(0x4d51a0u32); cpu.push(0x4c4373); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c4393; continue; }
  pc = 0x4c4377; continue;
 }
 0x4c4377 => {
  { cpu.sub8(cpu.r8(0xfffffefdu32.wrapping_add(cpu.ebp)), 0x3au8); }
  if !cpu.zf { pc = 0x4c4393; continue; }
  pc = 0x4c4380; continue;
 }
 0x4c4380 => {
  { let v: u32 = cpu.r8(0xfffffefcu32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c438d); f_004c32dd(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.sub32(cpu.esi, 0x40u32); cpu.esi = v; }
  pc = 0x4c4393; continue;
 }
 0x4c4393 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c4398(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c4398); }
 let mut pc: u32 = 0x4c4398;
 loop { match pc {
 0x4c4398 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x4c43ef; continue; }
  pc = 0x4c43a4; continue;
 }
 0x4c43a4 => {
  { cpu.sub32(cpu.ebx, 0x1fu32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4c43ef; continue; }
  pc = 0x4c43a9; continue;
 }
 0x4c43a9 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x4c43b1); f_004c5a9a(cpu);
  { let v: u8 = cpu.r8(0xau32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0xau32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u8 = (cpu.ebx as u8).wrapping_add(0x40u8); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0x3au8; cpu.w8(0x9u32.wrapping_add(cpu.ebp), v); }
  let t = cpu.r32(0x4d519cu32); cpu.push(0x4c43ca); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c43dd; continue; }
  pc = 0x4c43ce; continue;
 }
 0x4c43ce => {
  { let v: u32 = cpu.xor32(cpu.esi, cpu.esi); cpu.esi = v; }
  pc = 0x4c43d0; continue;
 }
 0x4c43d0 => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x4c43d7); f_004c5afb(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x4c4408; continue;
 }
 0x4c43dd => {
  let t = cpu.r32(0x4d50acu32); cpu.push(0x4c43e3); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c43e9); f_004c3d30(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.or32(cpu.esi, 0xffffffffu32); cpu.esi = v; }
  pc = 0x4c43d0; continue;
 }
 0x4c43ef => {
  cpu.push(0x4c43f4); f_004c3da3(cpu);
  { let v: u32 = 0xdu32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x4c43ff); f_004c3dac(cpu);
  { let v: u32 = 0xfu32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x4c4408; continue;
 }
 0x4c4408 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c440b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c440b); }
 let mut pc: u32 = 0x4c440b;
 loop { match pc {
 0x4c440b => {
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.push(v); }
  let t = cpu.r32(0x4d518cu32); cpu.push(0x4c4415); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4c4421; continue; }
  pc = 0x4c4419; continue;
 }
 0x4c4419 => {
  let t = cpu.r32(0x4d50acu32); cpu.push(0x4c441f); cpu.call(t);
  pc = 0x4c4423; continue;
 }
 0x4c4421 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x4c4423; continue;
 }
 0x4c4423 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c4432; continue; }
  pc = 0x4c4427; continue;
 }
 0x4c4427 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c442d); f_004c3d30(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c4432 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c4435(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c4435); }
 let mut pc: u32 = 0x4c4435;
 loop { match pc {
 0x4c4435 => {
  { cpu.sub32(cpu.r32(0x4fed4cu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4c444c; continue; }
  pc = 0x4c443e; continue;
 }
 0x4c443e => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x4c4449); f_004c7e7b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c444c => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4feb40u32); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.and32(cpu.eax, 0x1u32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c445d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c445d); }
 let mut pc: u32 = 0x4c445d;
 loop { match pc {
 0x4c445d => {
  { cpu.sub32(cpu.r32(0x4fed4cu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4c4474; continue; }
  pc = 0x4c4466; continue;
 }
 0x4c4466 => {
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x4c4471); f_004c7e7b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c4474 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4feb40u32); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.and32(cpu.eax, 0x4u32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c4485(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c4485); }
 let mut pc: u32 = 0x4c4485;
 loop { match pc {
 0x4c4485 => {
  { cpu.sub32(cpu.r32(0x4fed4cu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4c449c; continue; }
  pc = 0x4c448e; continue;
 }
 0x4c448e => {
  { let v = 0x8u32; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x4c4499); f_004c7e7b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c449c => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4feb40u32); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.and32(cpu.eax, 0x8u32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c44b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c44b0); }
 let mut pc: u32 = 0x4c44b0;
 loop { match pc {
 0x4c44b0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x4c44bb); f_004caae8(cpu);
  cpu.push(0x4c44c0); f_004c44cd(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c44cd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c44cd); }
 let mut pc: u32 = 0x4c44cd;
 loop { match pc {
 0x4c44cd => {
  { let v = cpu.edx; cpu.push(v); }
  {  }
  { let v = cpu.fpu_control; cpu.w16(0x0u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x4c4541; continue; }
  pc = 0x4c44d4; continue;
 }
 0x4c44d4 => {
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.esp)), 0x27fu16); }
  if cpu.zf { pc = 0x4c44e1; continue; }
  pc = 0x4c44dc; continue;
 }
 0x4c44dc => {
  cpu.push(0x4c44e1); f_004caa75(cpu);
  pc = 0x4c44e1; continue;
 }
 0x4c44e1 => {
  { cpu.sub32(cpu.eax, 0x3ff00000u32); }
  if !cpu.cf { pc = 0x4c4515; continue; }
  pc = 0x4c44e8; continue;
 }
 0x4c44e8 => {
  { cpu.fpush(1.0); }
  { let v = cpu.st(0) + cpu.st(1); cpu.set_st(0, v); }
  { cpu.fpush(1.0); }
  { let v = cpu.st(0) - cpu.st(2); cpu.set_st(0, v); }
  { let v = cpu.st(1) * cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0).sqrt(); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(1).atan2(cpu.st(0)); cpu.fpop(); cpu.set_st(0, v); }
  pc = 0x4c44f8; continue;
 }
 0x4c44f8 => {
  { cpu.sub32(cpu.r32(0x9b3b00u32), 0x0u32); }
  if !cpu.zf { pc = 0x4caafe; continue; }
  pc = 0x4c4505; continue;
 }
 0x4c4505 => {
  { let v: u32 = 0xdu32; cpu.edx = v; }
  { let v: u32 = 0x4fe8e0u32; cpu.ecx = v; }
  pc = 0x4cab0b; continue;
 }
 0x4c4515 => {
  if (!cpu.cf && !cpu.zf) { pc = 0x4c454f; continue; }
  pc = 0x4c4517; continue;
 }
 0x4c4517 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0xfffffu32; cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.r32(0x8u32.wrapping_add(cpu.esp))); cpu.eax = v; }
  if !cpu.zf { pc = 0x4c454f; continue; }
  pc = 0x4c4528; continue;
 }
 0x4c4528 => {
  { let v: u32 = cpu.and32(cpu.ecx, 0x80000000u32); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  if cpu.zf { pc = 0x4c4536; continue; }
  pc = 0x4c4532; continue;
 }
 0x4c4532 => {
  { cpu.fpush(std::f64::consts::PI); }
  pc = 0x4c44f8; continue;
 }
 0x4c4536 => {
  { cpu.fpush(0.0); }
  pc = 0x4c44f8; continue;
 }
 0x4c453a => {
  cpu.push(0x4c453f); f_004caa8c(cpu);
  pc = 0x4c455c; continue;
 }
 0x4c4541 => {
  { cpu.and32(cpu.eax, 0xfffffu32); }
  if !cpu.zf { pc = 0x4c453a; continue; }
  pc = 0x4c4548; continue;
 }
 0x4c4548 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esp)), 0x0u32); }
  if !cpu.zf { pc = 0x4c453a; continue; }
  pc = 0x4c454f; continue;
 }
 0x4c454f => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf80(0x4ff2a0u32); cpu.fpush(v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x4c455c; continue;
 }
 0x4c455c => {
  { cpu.sub32(cpu.r32(0x9b3b00u32), 0x0u32); }
  if !cpu.zf { pc = 0x4caafe; continue; }
  pc = 0x4c4569; continue;
 }
 0x4c4569 => {
  { let v: u32 = 0xdu32; cpu.edx = v; }
  { let v: u32 = 0x4fe8e0u32; cpu.ecx = v; }
  cpu.push(0x4c4579); f_004caa17(cpu);
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4caafe => {
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.esp)), 0x27fu16); }
  if cpu.zf { pc = 0x4cab09; continue; }
  pc = 0x4cab06; continue;
 }
 0x4cab06 => {
  { cpu.fpu_control = cpu.r16(0x0u32.wrapping_add(cpu.esp)); }
  pc = 0x4cab09; continue;
 }
 0x4cab09 => {
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4cab0b => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), 0x27fu16); }
  if cpu.zf { pc = 0x4cab33; continue; }
  pc = 0x4cab15; continue;
 }
 0x4cab15 => {
  { let v: u16 = cpu.and16((cpu.eax as u16), 0x20u16); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  if cpu.zf { pc = 0x4cab30; continue; }
  pc = 0x4cab1b; continue;
 }
 0x4cab1b => {
  {  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v: u16 = cpu.and16((cpu.eax as u16), 0x20u16); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  if cpu.zf { pc = 0x4cab30; continue; }
  pc = 0x4cab24; continue;
 }
 0x4cab24 => {
  { let v: u32 = 0x8u32; cpu.eax = v; }
  cpu.push(0x4cab2e); f_004caa17(cpu);
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4cab30 => {
  { cpu.fpu_control = cpu.r16(0x0u32.wrapping_add(cpu.esp)); }
  pc = 0x4cab33; continue;
 }
 0x4cab33 => {
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c4580(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c4580); }
 let mut pc: u32 = 0x4c4580;
 loop { match pc {
 0x4c4580 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf64(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  cpu.push(0x4c4595); f_004c45a2(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c45a2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c45a2); }
 let mut pc: u32 = 0x4c45a2;
 loop { match pc {
 0x4c45a2 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  {  }
  { let v = cpu.fpu_control; cpu.w16(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.esp)), 0x27fu16); }
  if cpu.zf { pc = 0x4c45b6; continue; }
  pc = 0x4c45b1; continue;
 }
 0x4c45b1 => {
  cpu.push(0x4c45b6); f_004caa75(cpu);
  pc = 0x4c45b6; continue;
 }
 0x4c45b6 => {
  { let v: u32 = cpu.ecx & 0x7ff00000u32; cpu.ecx = v; }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { cpu.sub32(cpu.ecx, 0x7ff00000u32); }
  if cpu.zf { pc = 0x4c4669; continue; }
  pc = 0x4c45cc; continue;
 }
 0x4c45cc => {
  cpu.push(0x4c45d1); f_004caaa5(cpu);
  if cpu.zf { pc = 0x4c4665; continue; }
  pc = 0x4c45d7; continue;
 }
 0x4c45d7 => {
  { cpu.and32(cpu.eax, 0x7ff00000u32); }
  if cpu.zf { pc = 0x4c46d8; continue; }
  pc = 0x4c45e2; continue;
 }
 0x4c45e2 => {
  { let v: u8 = cpu.r8(0xfu32.wrapping_add(cpu.esp)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.and8((cpu.ecx as u8), 0x80u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  if !cpu.zf { pc = 0x4c4750; continue; }
  pc = 0x4c45ef; continue;
 }
 0x4c45ef => {
  { let v = cpu.st(1) * cpu.st(0).log2(); cpu.fpop(); cpu.set_st(0, v); }
  cpu.push(0x4c45f6); f_004caa60(cpu);
  { cpu.sub8((cpu.ecx as u8), 0x1u8); }
  if !cpu.zf { pc = 0x4c45fd; continue; }
  pc = 0x4c45fb; continue;
 }
 0x4c45fb => {
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  pc = 0x4c45fd; continue;
 }
 0x4c45fd => {
  { cpu.sub32(cpu.r32(0x9b3b00u32), 0x0u32); }
  if !cpu.zf { pc = 0x4caafe; continue; }
  pc = 0x4c460a; continue;
 }
 0x4c460a => {
  { let v: u32 = 0x4fe8f8u32; cpu.ecx = v; }
  { let v: u32 = 0x1du32; cpu.edx = v; }
  pc = 0x4cab49; continue;
 }
 0x4c461a => {
  { cpu.sub32(cpu.r32(0x9b3b00u32), 0x0u32); }
  if !cpu.zf { pc = 0x4caafe; continue; }
  pc = 0x4c4627; continue;
 }
 0x4c4627 => {
  { let v: u32 = 0x4fe8f8u32; cpu.ecx = v; }
  { let v: u32 = 0x1du32; cpu.edx = v; }
  cpu.push(0x4c4637); f_004caa00(cpu);
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c4639 => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.edx = v; }
  cpu.push(0x4c4642); f_004caaa5(cpu);
  { cpu.and8(cpu.r8(0x16u32.wrapping_add(cpu.esp)), 0x8u8); }
  if !cpu.zf { pc = 0x4c464c; continue; }
  pc = 0x4c4649; continue;
 }
 0x4c4649 => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  pc = 0x4c467f; continue;
 }
 0x4c464c => {
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x4c461a; continue;
 }
 0x4c4655 => {
  { cpu.and8(cpu.r8(0xeu32.wrapping_add(cpu.esp)), 0x8u8); }
  if !cpu.zf { pc = 0x4c464c; continue; }
  pc = 0x4c465c; continue;
 }
 0x4c465c => {
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v: u32 = 0x7u32; cpu.eax = v; }
  pc = 0x4c461a; continue;
 }
 0x4c4665 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x4c467f; continue;
 }
 0x4c4669 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0xfffffu32; cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.r32(0x10u32.wrapping_add(cpu.esp))); cpu.eax = v; }
  if !cpu.zf { pc = 0x4c4639; continue; }
  pc = 0x4c4676; continue;
 }
 0x4c4676 => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.edx = v; }
  cpu.push(0x4c467f); f_004caaa5(cpu);
  pc = 0x4c467f; continue;
 }
 0x4c467f => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.eax & 0x7ff00000u32; cpu.eax = v; }
  { let v: u32 = cpu.edx & 0xfffffu32; cpu.edx = v; }
  { cpu.sub32(cpu.eax, 0x7ff00000u32); }
  if !cpu.zf { pc = 0x4c469d; continue; }
  pc = 0x4c4697; continue;
 }
 0x4c4697 => {
  { let v: u32 = cpu.or32(cpu.edx, cpu.r32(0x8u32.wrapping_add(cpu.esp))); cpu.edx = v; }
  if !cpu.zf { pc = 0x4c4655; continue; }
  pc = 0x4c469d; continue;
 }
 0x4c469d => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x4c465c; continue; }
  pc = 0x4c46a1; continue;
 }
 0x4c46a1 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x74u32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf64(0x8u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  {  }
  cpu.unimplemented(0x4c46b2, "Fnsave");
  cpu.push(0x4c46ba); f_004cadf7(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.unimplemented(0x4c46be, "Frstor");
  { let v = cpu.rf64(0x0u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0x74u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4caafe; continue; }
  pc = 0x4c46ce; continue;
 }
 0x4c46ce => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x4c461a; continue;
 }
 0x4c46d8 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xfffffu32; cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.r32(0x8u32.wrapping_add(cpu.esp))); cpu.eax = v; }
  if !cpu.zf { pc = 0x4c45e2; continue; }
  pc = 0x4c46eb; continue;
 }
 0x4c46eb => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, 0x7ff00000u32); }
  if cpu.zf { pc = 0x4c4735; continue; }
  pc = 0x4c46f8; continue;
 }
 0x4c46f8 => {
  cpu.push(0x4c46fd); f_004c4775(cpu);
  { let v: u8 = cpu.r8(0xfu32.wrapping_add(cpu.esp)); cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = cpu.shr8(((cpu.ecx >> 8) as u8), 7u32); cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  { cpu.and32(cpu.r32(0x17u32.wrapping_add(cpu.esp)), 0x80u32); }
  if cpu.zf { pc = 0x4c4724; continue; }
  pc = 0x4c470e; continue;
 }
 0x4c470e => {
  { let v = cpu.rf80(0x4ff2d0u32); cpu.fpush(v); }
  { cpu.and8(((cpu.ecx >> 8) as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x4c471a; continue; }
  pc = 0x4c4718; continue;
 }
 0x4c4718 => {
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  pc = 0x4c471a; continue;
 }
 0x4c471a => {
  { let v: u32 = 0x2u32; cpu.eax = v; }
  pc = 0x4c461a; continue;
 }
 0x4c4724 => {
  { cpu.fpush(0.0); }
  { cpu.and8(((cpu.ecx >> 8) as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x4caafe; continue; }
  pc = 0x4c472e; continue;
 }
 0x4c472e => {
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  pc = 0x4caafe; continue;
 }
 0x4c4735 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u32 = cpu.eax & 0xfffffu32; cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.r32(0x10u32.wrapping_add(cpu.esp))); cpu.eax = v; }
  if !cpu.zf { pc = 0x4c4749; continue; }
  pc = 0x4c4742; continue;
 }
 0x4c4742 => {
  { cpu.fpush(1.0); }
  pc = 0x4caafe; continue;
 }
 0x4c4749 => {
  { cpu.fpush(0.0); }
  pc = 0x4caafe; continue;
 }
 0x4c4750 => {
  { let v = cpu.st(1); cpu.fpush(v); }
  cpu.push(0x4c4757); f_004c4775(cpu);
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x4c45ef; continue; }
  pc = 0x4c4761; continue;
 }
 0x4c4761 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf80(0x4ff2a0u32); cpu.fpush(v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x4c461a; continue;
 }
 0x4caafe => {
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.esp)), 0x27fu16); }
  if cpu.zf { pc = 0x4cab09; continue; }
  pc = 0x4cab06; continue;
 }
 0x4cab06 => {
  { cpu.fpu_control = cpu.r16(0x0u32.wrapping_add(cpu.esp)); }
  pc = 0x4cab09; continue;
 }
 0x4cab09 => {
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4cab49 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0x7ff00000u32); cpu.eax = v; }
  if cpu.zf { pc = 0x4cab9a; continue; }
  pc = 0x4cab5d; continue;
 }
 0x4cab5d => {
  { cpu.sub32(cpu.eax, 0x7ff00000u32); }
  if cpu.zf { pc = 0x4cabc3; continue; }
  pc = 0x4cab64; continue;
 }
 0x4cab64 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), 0x27fu16); }
  if cpu.zf { pc = 0x4cab98; continue; }
  pc = 0x4cab6e; continue;
 }
 0x4cab6e => {
  { let v: u16 = cpu.and16((cpu.eax as u16), 0x20u16); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  if !cpu.zf { pc = 0x4cab95; continue; }
  pc = 0x4cab74; continue;
 }
 0x4cab74 => {
  {  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v: u16 = cpu.and16((cpu.eax as u16), 0x20u16); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  if cpu.zf { pc = 0x4cab95; continue; }
  pc = 0x4cab7d; continue;
 }
 0x4cab7d => {
  { let v: u32 = 0x8u32; cpu.eax = v; }
  pc = 0x4cab82; continue;
 }
 0x4cab82 => {
  { cpu.sub32(cpu.edx, 0x1du32); }
  if cpu.zf { pc = 0x4cab8e; continue; }
  pc = 0x4cab87; continue;
 }
 0x4cab87 => {
  cpu.push(0x4cab8c); f_004caa17(cpu);
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4cab8e => {
  cpu.push(0x4cab93); f_004caa00(cpu);
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4cab95 => {
  { cpu.fpu_control = cpu.r16(0x0u32.wrapping_add(cpu.esp)); }
  pc = 0x4cab98; continue;
 }
 0x4cab98 => {
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4cab9a => {
  { let v = cpu.rf64(0x4d6edcu32); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { cpu.fscale(); }
  { let v = cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0).abs(); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x4d6eccu32); cpu.fcom(a, b); cpu.fpop();  }
  {  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  { let v: u32 = 0x4u32; cpu.eax = v; }
  if !cpu.cf { pc = 0x4cab82; continue; }
  pc = 0x4cabbb; continue;
 }
 0x4cabbb => {
  { let v = cpu.st(0) * cpu.rf64(0x4d6eecu32); cpu.set_st(0, v); }
  pc = 0x4cab82; continue;
 }
 0x4cabc3 => {
  { let v = cpu.rf64(0x4d6ed4u32); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { cpu.fscale(); }
  { let v = cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0).abs(); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x4d6ec4u32); cpu.fcom(a, b); cpu.fpop();  }
  {  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  { let v: u32 = 0x3u32; cpu.eax = v; }
  if (cpu.cf || cpu.zf) { pc = 0x4cab82; continue; }
  pc = 0x4cabe4; continue;
 }
 0x4cabe4 => {
  { let v = cpu.st(0) * cpu.rf64(0x4d6ee4u32); cpu.set_st(0, v); }
  pc = 0x4cab82; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c4775(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c4775); }
 let mut pc: u32 = 0x4c4775;
 loop { match pc {
 0x4c4775 => {
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.round(cpu.st(0)); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u8 = 0x0u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  {  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if !cpu.zf { pc = 0x4c479a; continue; }
  pc = 0x4c4783; continue;
 }
 0x4c4783 => {
  { let v = cpu.st(0) * cpu.rf64(0x4fe8f0u32); cpu.set_st(0, v); }
  { let v: u8 = cpu.inc8((cpu.ecx as u8)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.round(cpu.st(0)); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.fcom(a, b); cpu.fpop(); cpu.fpop();  }
  {  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if !cpu.zf { pc = 0x4c4799; continue; }
  pc = 0x4c4797; continue;
 }
 0x4c4797 => {
  { let v: u8 = cpu.inc8((cpu.ecx as u8)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  pc = 0x4c4799; continue;
 }
 0x4c4799 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c479a => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c4870(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c4870); }
 let mut pc: u32 = 0x4c4870;
 loop { match pc {
 0x4c4870 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u8 = cpu.r8(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.df = true; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x4c4891; continue; }
  pc = 0x4c488d; continue;
 }
 0x4c488d => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4c4893; continue;
 }
 0x4c4891 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x4c4893; continue;
 }
 0x4c4893 => {
  { cpu.df = false; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c4897(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c4897); }
 let mut pc: u32 = 0x4c4897;
 loop { match pc {
 0x4c4897 => {
  { let v: u32 = cpu.r32(0x4fe754u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c48a2; continue; }
  pc = 0x4c48a0; continue;
 }
 0x4c48a0 => {
  let t = cpu.eax; cpu.push(0x4c48a2); cpu.call(t);
  pc = 0x4c48a2; continue;
 }
 0x4c48a2 => {
  { let v = 0x4de49cu32; cpu.push(v); }
  { let v = 0x4de488u32; cpu.push(v); }
  cpu.push(0x4c48b1); f_004c499d(cpu);
  { let v = 0x4de484u32; cpu.push(v); }
  { let v = 0x4de000u32; cpu.push(v); }
  cpu.push(0x4c48c0); f_004c499d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c48c4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c48c4); }
 let mut pc: u32 = 0x4c48c4;
 loop { match pc {
 0x4c48c4 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x4c48d1); f_004c48e6(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c48d5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c48d5); }
 let mut pc: u32 = 0x4c48d5;
 loop { match pc {
 0x4c48d5 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x4c48e2); f_004c48e6(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c48e6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c48e6); }
 let mut pc: u32 = 0x4c48e6;
 loop { match pc {
 0x4c48e6 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4c48ec); f_004c498b(cpu);
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.sub32(cpu.r32(0x9b3ba8u32), cpu.edi); }
  if !cpu.zf { pc = 0x4c4908; continue; }
  pc = 0x4c48f7; continue;
 }
 0x4c48f7 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.push(v); }
  let t = cpu.r32(0x4d5178u32); cpu.push(0x4c4901); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4d517cu32); cpu.push(0x4c4908); cpu.call(t);
  pc = 0x4c4908; continue;
 }
 0x4c4908 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.esp)), 0x0u32); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x9b3ba4u32, v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x9b3ba0u32, v); }
  if !cpu.zf { pc = 0x4c495c; continue; }
  pc = 0x4c4920; continue;
 }
 0x4c4920 => {
  { let v: u32 = cpu.r32(0xd3f8dcu32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c494b; continue; }
  pc = 0x4c4929; continue;
 }
 0x4c4929 => {
  { let v: u32 = cpu.r32(0xd3f8d8u32); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ecx); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x4c494a; continue; }
  pc = 0x4c4937; continue;
 }
 0x4c4937 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c493f; continue; }
  pc = 0x4c493d; continue;
 }
 0x4c493d => {
  let t = cpu.eax; cpu.push(0x4c493f); cpu.call(t);
  pc = 0x4c493f; continue;
 }
 0x4c493f => {
  { let v: u32 = cpu.esi.wrapping_sub(0x4u32); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.r32(0xd3f8dcu32)); }
  if !cpu.cf { pc = 0x4c4937; continue; }
  pc = 0x4c494a; continue;
 }
 0x4c494a => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x4c494b; continue;
 }
 0x4c494b => {
  { let v = 0x4de4a8u32; cpu.push(v); }
  { let v = 0x4de4a0u32; cpu.push(v); }
  cpu.push(0x4c495a); f_004c499d(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c495c; continue;
 }
 0x4c495c => {
  { let v = 0x4de4b4u32; cpu.push(v); }
  { let v = 0x4de4acu32; cpu.push(v); }
  cpu.push(0x4c496b); f_004c499d(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  if cpu.zf { pc = 0x4c4979; continue; }
  pc = 0x4c4972; continue;
 }
 0x4c4972 => {
  cpu.push(0x4c4977); f_004c4994(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c4979 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.w32(0x9b3ba8u32, v); }
  let t = cpu.r32(0x4d50ccu32); cpu.push(0x4c4989); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c498b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c498b); }
 let mut pc: u32 = 0x4c498b;
 loop { match pc {
 0x4c498b => {
  { let v = 0xdu32; cpu.push(v); }
  cpu.push(0x4c4992); f_004c5a9a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c4994(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c4994); }
 let mut pc: u32 = 0x4c4994;
 loop { match pc {
 0x4c4994 => {
  { let v = 0xdu32; cpu.push(v); }
  cpu.push(0x4c499b); f_004c5afb(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c499d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c499d); }
 let mut pc: u32 = 0x4c499d;
 loop { match pc {
 0x4c499d => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  pc = 0x4c49a2; continue;
 }
 0x4c49a2 => {
  { cpu.sub32(cpu.esi, cpu.r32(0xcu32.wrapping_add(cpu.esp))); }
  if !cpu.cf { pc = 0x4c49b5; continue; }
  pc = 0x4c49a8; continue;
 }
 0x4c49a8 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c49b0; continue; }
  pc = 0x4c49ae; continue;
 }
 0x4c49ae => {
  let t = cpu.eax; cpu.push(0x4c49b0); cpu.call(t);
  pc = 0x4c49b0; continue;
 }
 0x4c49b0 => {
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  pc = 0x4c49a2; continue;
 }
 0x4c49b5 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c49b7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c49b7); }
 let mut pc: u32 = 0x4c49b7;
 loop { match pc {
 0x4c49b7 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.push(v); }
  let t = cpu.r32(0x4d5180u32); cpu.push(0x4c49c3); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4c49cf; continue; }
  pc = 0x4c49c7; continue;
 }
 0x4c49c7 => {
  let t = cpu.r32(0x4d50acu32); cpu.push(0x4c49cd); cpu.call(t);
  pc = 0x4c49d1; continue;
 }
 0x4c49cf => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x4c49d1; continue;
 }
 0x4c49d1 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c49e0; continue; }
  pc = 0x4c49d5; continue;
 }
 0x4c49d5 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c49db); f_004c3d30(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c49e0 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c49e3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c49e3); }
 let mut pc: u32 = 0x4c49e3;
 loop { match pc {
 0x4c49e3 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  {  }
  { let v = cpu.fpu_control; cpu.w16(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c49f4); f_004c4a2e(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = !cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esi & cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax & cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.esi, cpu.eax); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c4a0b); f_004c4ac0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.fpu_control = cpu.r16(0xcu32.wrapping_add(cpu.ebp)); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c4a18(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c4a18); }
 let mut pc: u32 = 0x4c4a18;
 loop { match pc {
 0x4c4a18 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0xfff7ffffu32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x4c4a2b); f_004c49e3(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c4a2e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c4a2e); }
 let mut pc: u32 = 0x4c4a2e;
 loop { match pc {
 0x4c4a2e => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { cpu.and8((cpu.ebx as u8), 0x1u8); }
  { let v = cpu.edi; cpu.push(v); }
  if cpu.zf { pc = 0x4c4a3f; continue; }
  pc = 0x4c4a3c; continue;
 }
 0x4c4a3c => {
  { let v = 0x10u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x4c4a3f; continue;
 }
 0x4c4a3f => {
  { cpu.and8((cpu.ebx as u8), 0x4u8); }
  if cpu.zf { pc = 0x4c4a46; continue; }
  pc = 0x4c4a44; continue;
 }
 0x4c4a44 => {
  { let v: u8 = (cpu.eax as u8) | 0x8u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x4c4a46; continue;
 }
 0x4c4a46 => {
  { cpu.and8((cpu.ebx as u8), 0x8u8); }
  if cpu.zf { pc = 0x4c4a4d; continue; }
  pc = 0x4c4a4b; continue;
 }
 0x4c4a4b => {
  { let v: u8 = (cpu.eax as u8) | 0x4u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x4c4a4d; continue;
 }
 0x4c4a4d => {
  { cpu.and8((cpu.ebx as u8), 0x10u8); }
  if cpu.zf { pc = 0x4c4a54; continue; }
  pc = 0x4c4a52; continue;
 }
 0x4c4a52 => {
  { let v: u8 = (cpu.eax as u8) | 0x2u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x4c4a54; continue;
 }
 0x4c4a54 => {
  { cpu.and8((cpu.ebx as u8), 0x20u8); }
  if cpu.zf { pc = 0x4c4a5b; continue; }
  pc = 0x4c4a59; continue;
 }
 0x4c4a59 => {
  { let v: u8 = (cpu.eax as u8) | 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x4c4a5b; continue;
 }
 0x4c4a5b => {
  { cpu.and8((cpu.ebx as u8), 0x2u8); }
  if cpu.zf { pc = 0x4c4a65; continue; }
  pc = 0x4c4a60; continue;
 }
 0x4c4a60 => {
  { let v: u32 = cpu.eax | 0x80000u32; cpu.eax = v; }
  pc = 0x4c4a65; continue;
 }
 0x4c4a65 => {
  { let v: u32 = (cpu.ebx as u16) as u32; cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = 0xc00u32; cpu.esi = v; }
  { let v: u32 = 0x300u32; cpu.edi = v; }
  { let v: u32 = cpu.and32(cpu.edx, cpu.esi); cpu.edx = v; }
  { let v: u32 = 0x200u32; cpu.ebp = v; }
  if cpu.zf { pc = 0x4c4a9d; continue; }
  pc = 0x4c4a7e; continue;
 }
 0x4c4a7e => {
  { cpu.sub32(cpu.edx, 0x400u32); }
  if cpu.zf { pc = 0x4c4a9a; continue; }
  pc = 0x4c4a86; continue;
 }
 0x4c4a86 => {
  { cpu.sub32(cpu.edx, 0x800u32); }
  if cpu.zf { pc = 0x4c4a96; continue; }
  pc = 0x4c4a8e; continue;
 }
 0x4c4a8e => {
  { cpu.sub32(cpu.edx, cpu.esi); }
  if !cpu.zf { pc = 0x4c4a9d; continue; }
  pc = 0x4c4a92; continue;
 }
 0x4c4a92 => {
  { let v: u32 = cpu.eax | cpu.edi; cpu.eax = v; }
  pc = 0x4c4a9d; continue;
 }
 0x4c4a96 => {
  { let v: u32 = cpu.eax | cpu.ebp; cpu.eax = v; }
  pc = 0x4c4a9d; continue;
 }
 0x4c4a9a => {
  { let v: u8 = ((cpu.eax >> 8) as u8) | 0x1u8; cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  pc = 0x4c4a9d; continue;
 }
 0x4c4a9d => {
  { let v: u32 = cpu.and32(cpu.ecx, cpu.edi); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  if cpu.zf { pc = 0x4c4aad; continue; }
  pc = 0x4c4aa2; continue;
 }
 0x4c4aa2 => {
  { cpu.sub32(cpu.ecx, cpu.ebp); }
  if !cpu.zf { pc = 0x4c4ab2; continue; }
  pc = 0x4c4aa6; continue;
 }
 0x4c4aa6 => {
  { let v: u32 = cpu.eax | 0x10000u32; cpu.eax = v; }
  pc = 0x4c4ab2; continue;
 }
 0x4c4aad => {
  { let v: u32 = cpu.eax | 0x20000u32; cpu.eax = v; }
  pc = 0x4c4ab2; continue;
 }
 0x4c4ab2 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { cpu.and8(((cpu.ebx >> 8) as u8), 0x10u8); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  if cpu.zf { pc = 0x4c4abf; continue; }
  pc = 0x4c4aba; continue;
 }
 0x4c4aba => {
  { let v: u32 = cpu.or32(cpu.eax, 0x40000u32); cpu.eax = v; }
  pc = 0x4c4abf; continue;
 }
 0x4c4abf => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c4ac0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c4ac0); }
 let mut pc: u32 = 0x4c4ac0;
 loop { match pc {
 0x4c4ac0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.and8((cpu.ebx as u8), 0x10u8); }
  if cpu.zf { pc = 0x4c4ad0; continue; }
  pc = 0x4c4acd; continue;
 }
 0x4c4acd => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x4c4ad0; continue;
 }
 0x4c4ad0 => {
  { cpu.and8((cpu.ebx as u8), 0x8u8); }
  if cpu.zf { pc = 0x4c4ad7; continue; }
  pc = 0x4c4ad5; continue;
 }
 0x4c4ad5 => {
  { let v: u8 = (cpu.eax as u8) | 0x4u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x4c4ad7; continue;
 }
 0x4c4ad7 => {
  { cpu.and8((cpu.ebx as u8), 0x4u8); }
  if cpu.zf { pc = 0x4c4ade; continue; }
  pc = 0x4c4adc; continue;
 }
 0x4c4adc => {
  { let v: u8 = (cpu.eax as u8) | 0x8u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x4c4ade; continue;
 }
 0x4c4ade => {
  { cpu.and8((cpu.ebx as u8), 0x2u8); }
  if cpu.zf { pc = 0x4c4ae5; continue; }
  pc = 0x4c4ae3; continue;
 }
 0x4c4ae3 => {
  { let v: u8 = (cpu.eax as u8) | 0x10u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x4c4ae5; continue;
 }
 0x4c4ae5 => {
  { cpu.and8((cpu.ebx as u8), 0x1u8); }
  if cpu.zf { pc = 0x4c4aec; continue; }
  pc = 0x4c4aea; continue;
 }
 0x4c4aea => {
  { let v: u8 = (cpu.eax as u8) | 0x20u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x4c4aec; continue;
 }
 0x4c4aec => {
  { cpu.and32(cpu.ebx, 0x80000u32); }
  if cpu.zf { pc = 0x4c4af6; continue; }
  pc = 0x4c4af4; continue;
 }
 0x4c4af4 => {
  { let v: u8 = (cpu.eax as u8) | 0x2u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x4c4af6; continue;
 }
 0x4c4af6 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = 0x300u32; cpu.edx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, cpu.edx); cpu.ecx = v; }
  { let v: u32 = 0x200u32; cpu.esi = v; }
  if cpu.zf { pc = 0x4c4b23; continue; }
  pc = 0x4c4b06; continue;
 }
 0x4c4b06 => {
  { cpu.sub32(cpu.ecx, 0x100u32); }
  if cpu.zf { pc = 0x4c4b20; continue; }
  pc = 0x4c4b0e; continue;
 }
 0x4c4b0e => {
  { cpu.sub32(cpu.ecx, cpu.esi); }
  if cpu.zf { pc = 0x4c4b1b; continue; }
  pc = 0x4c4b12; continue;
 }
 0x4c4b12 => {
  { cpu.sub32(cpu.ecx, cpu.edx); }
  if !cpu.zf { pc = 0x4c4b23; continue; }
  pc = 0x4c4b16; continue;
 }
 0x4c4b16 => {
  { let v: u8 = ((cpu.eax >> 8) as u8) | 0xcu8; cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  pc = 0x4c4b23; continue;
 }
 0x4c4b1b => {
  { let v: u8 = ((cpu.eax >> 8) as u8) | 0x8u8; cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  pc = 0x4c4b23; continue;
 }
 0x4c4b20 => {
  { let v: u8 = ((cpu.eax >> 8) as u8) | 0x4u8; cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  pc = 0x4c4b23; continue;
 }
 0x4c4b23 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x30000u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x4c4b39; continue; }
  pc = 0x4c4b2d; continue;
 }
 0x4c4b2d => {
  { cpu.sub32(cpu.ecx, 0x10000u32); }
  if !cpu.zf { pc = 0x4c4b3b; continue; }
  pc = 0x4c4b35; continue;
 }
 0x4c4b35 => {
  { let v: u32 = cpu.eax | cpu.esi; cpu.eax = v; }
  pc = 0x4c4b3b; continue;
 }
 0x4c4b39 => {
  { let v: u32 = cpu.eax | cpu.edx; cpu.eax = v; }
  pc = 0x4c4b3b; continue;
 }
 0x4c4b3b => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.and32(cpu.ebx, 0x40000u32); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  if cpu.zf { pc = 0x4c4b48; continue; }
  pc = 0x4c4b45; continue;
 }
 0x4c4b45 => {
  { let v: u8 = cpu.or8(((cpu.eax >> 8) as u8), 0x10u8); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  pc = 0x4c4b48; continue;
 }
 0x4c4b48 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c4b50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c4b50); }
 let mut pc: u32 = 0x4c4b50;
 loop { match pc {
 0x4c4b50 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x4c4c04; continue; }
  pc = 0x4c4b5d; continue;
 }
 0x4c4b5d => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.and32(cpu.edi, 0x3u32); }
  { let v = cpu.ebx; cpu.push(v); }
  if cpu.zf { pc = 0x4c4b7a; continue; }
  pc = 0x4c4b6b; continue;
 }
 0x4c4b6b => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x4c4bab; continue; }
  pc = 0x4c4b72; continue;
 }
 0x4c4b72 => {
  { cpu.and32(cpu.edi, 0x3u32); }
  if !cpu.zf { pc = 0x4c4b6b; continue; }
  pc = 0x4c4b7a; continue;
 }
 0x4c4b7a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = 0x7efefeffu32; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax ^ cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { cpu.and32(cpu.eax, 0x81010100u32); }
  if cpu.zf { pc = 0x4c4b7a; continue; }
  pc = 0x4c4b92; continue;
 }
 0x4c4b92 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x4c4bb8; continue; }
  pc = 0x4c4b99; continue;
 }
 0x4c4b99 => {
  { cpu.and8(((cpu.eax >> 8) as u8), ((cpu.eax >> 8) as u8)); }
  if cpu.zf { pc = 0x4c4bb3; continue; }
  pc = 0x4c4b9d; continue;
 }
 0x4c4b9d => {
  { cpu.and32(cpu.eax, 0xff0000u32); }
  if cpu.zf { pc = 0x4c4bae; continue; }
  pc = 0x4c4ba4; continue;
 }
 0x4c4ba4 => {
  { cpu.and32(cpu.eax, 0xff000000u32); }
  if !cpu.zf { pc = 0x4c4b7a; continue; }
  pc = 0x4c4bab; continue;
 }
 0x4c4bab => {
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  pc = 0x4c4bbb; continue;
 }
 0x4c4bae => {
  { let v: u32 = cpu.edi.wrapping_sub(0x2u32); cpu.edi = v; }
  pc = 0x4c4bbb; continue;
 }
 0x4c4bb3 => {
  { let v: u32 = cpu.edi.wrapping_sub(0x3u32); cpu.edi = v; }
  pc = 0x4c4bbb; continue;
 }
 0x4c4bb8 => {
  { let v: u32 = cpu.edi.wrapping_sub(0x4u32); cpu.edi = v; }
  pc = 0x4c4bbb; continue;
 }
 0x4c4bbb => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.and32(cpu.esi, 0x3u32); }
  if !cpu.zf { pc = 0x4c4bd0; continue; }
  pc = 0x4c4bc7; continue;
 }
 0x4c4bc7 => {
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4c4c1c; continue; }
  pc = 0x4c4bce; continue;
 }
 0x4c4bce => {
  pc = 0x4c4bec; continue;
 }
 0x4c4bd0 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x4c4c0a; continue; }
  pc = 0x4c4bd7; continue;
 }
 0x4c4bd7 => {
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if cpu.zf { pc = 0x4c4c00; continue; }
  pc = 0x4c4bdd; continue;
 }
 0x4c4bdd => {
  { cpu.and32(cpu.esi, 0x3u32); }
  if !cpu.zf { pc = 0x4c4bd0; continue; }
  pc = 0x4c4be5; continue;
 }
 0x4c4be5 => {
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4c4c1c; continue; }
  pc = 0x4c4bec; continue;
 }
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
  pc = 0x4c4c04; continue;
 }
 0x4c4c04 => {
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
pub fn f_004c4c73(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c4c73); }
 let mut pc: u32 = 0x4c4c73;
 loop { match pc {
 0x4c4c73 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d6910u32; cpu.push(v); }
  { let v = 0x4c69c4u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x58u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  let t = cpu.r32(0x4d5164u32); cpu.push(0x4c4c9f); cpu.call(t);
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u8 = ((cpu.eax >> 8) as u8); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx; cpu.w32(0x9b3b78u32, v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0xffu32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x9b3b74u32, v); }
  { let v: u32 = cpu.shl32(cpu.ecx, 8u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x9b3b70u32, v); }
  { let v: u32 = cpu.shr32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x9b3b6cu32, v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x4c4cd1); f_004c9255(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4c4cde; continue; }
  pc = 0x4c4cd6; continue;
 }
 0x4c4cd6 => {
  { let v = 0x1cu32; cpu.push(v); }
  cpu.push(0x4c4cdd); f_004c4da0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c4cde; continue;
 }
 0x4c4cde => {
  cpu.push(0x4c4ce3); f_004c58ec(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4c4cef; continue; }
  pc = 0x4c4ce7; continue;
 }
 0x4c4ce7 => {
  { let v = 0x10u32; cpu.push(v); }
  cpu.push(0x4c4cee); f_004c4da0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c4cef; continue;
 }
 0x4c4cef => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x4c4cf9); f_004c9099(cpu);
  let t = cpu.r32(0x4d5174u32); cpu.push(0x4c4cff); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0xd3f8ccu32, v); }
  cpu.push(0x4c4d09); f_004cb621(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x9b3bacu32, v); }
  cpu.push(0x4c4d13); f_004cb3d4(cpu);
  cpu.push(0x4c4d18); f_004cb31b(cpu);
  cpu.push(0x4c4d1d); f_004c4897(cpu);
  { let v: u32 = cpu.esi; cpu.w32(0xffffffd0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xffffffa4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4d516cu32); cpu.push(0x4c4d2a); cpu.call(t);
  cpu.push(0x4c4d2f); f_004cb2c3(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xffffff9cu32.wrapping_add(cpu.ebp), v); }
  { cpu.and8(cpu.r8(0xffffffd0u32.wrapping_add(cpu.ebp)), 0x1u8); }
  if cpu.zf { pc = 0x4c4d3e; continue; }
  pc = 0x4c4d38; continue;
 }
 0x4c4d38 => {
  { let v: u32 = cpu.r16(0xffffffd4u32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  pc = 0x4c4d41; continue;
 }
 0x4c4d3e => {
  { let v = 0xau32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x4c4d41; continue;
 }
 0x4c4d41 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xffffff9cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x4d5170u32); cpu.push(0x4c4d4d); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c4d53); f_00459030(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xffffffa0u32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c4d5c); f_004c48c4(cpu);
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
pub fn f_004c4d70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c4d70); }
 let mut pc: u32 = 0x4c4d70;
 loop { match pc {
 0x4c4d70 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esp = v; }
  { let v = cpu.r32(0xffffff98u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c4d7b); f_004c48d5(cpu);
  f_004c4d7b(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c4d7b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c4d7b); }
 let mut pc: u32 = 0x4c4d7b;
 loop { match pc {
 0x4c4d7b => {
  { cpu.sub32(cpu.r32(0x9b3bb4u32), 0x1u32); }
  if !cpu.zf { pc = 0x4c4d89; continue; }
  pc = 0x4c4d84; continue;
 }
 0x4c4d84 => {
  cpu.push(0x4c4d89); f_004cb753(cpu);
  pc = 0x4c4d89; continue;
 }
 0x4c4d89 => {
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x4c4d92); f_004cb78c(cpu);
  { let v = 0xffu32; cpu.push(v); }
  let t = cpu.r32(0x4fe910u32); cpu.push(0x4c4d9d); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c4da0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c4da0); }
 let mut pc: u32 = 0x4c4da0;
 loop { match pc {
 0x4c4da0 => {
  { cpu.sub32(cpu.r32(0x9b3bb4u32), 0x1u32); }
  if !cpu.zf { pc = 0x4c4dae; continue; }
  pc = 0x4c4da9; continue;
 }
 0x4c4da9 => {
  cpu.push(0x4c4dae); f_004cb753(cpu);
  pc = 0x4c4dae; continue;
 }
 0x4c4dae => {
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x4c4db7); f_004cb78c(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = 0xffu32; cpu.push(v); }
  let t = cpu.r32(0x4d50ccu32); cpu.push(0x4c4dc3); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c4dc4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c4dc4); }
 let mut pc: u32 = 0x4c4dc4;
 loop { match pc {
 0x4c4dc4 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.imul2_32(cpu.esi, cpu.r32(0x14u32.wrapping_add(cpu.esp))); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0xffffffe0u32); }
  { let v: u32 = cpu.esi; cpu.ebx = v; }
  if (!cpu.cf && !cpu.zf) { pc = 0x4c4de4; continue; }
  pc = 0x4c4dd7; continue;
 }
 0x4c4dd7 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x4c4dde; continue; }
  pc = 0x4c4ddb; continue;
 }
 0x4c4ddb => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x4c4dde; continue;
 }
 0x4c4dde => {
  { let v: u32 = cpu.esi.wrapping_add(0xfu32); cpu.esi = v; }
  { let v: u32 = cpu.esi & 0xfffffff0u32; cpu.esi = v; }
  pc = 0x4c4de4; continue;
 }
 0x4c4de4 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.esi, 0xffffffe0u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x4c4e25; continue; }
  pc = 0x4c4deb; continue;
 }
 0x4c4deb => {
  { cpu.sub32(cpu.ebx, cpu.r32(0x4ff1d0u32)); }
  if (!cpu.cf && !cpu.zf) { pc = 0x4c4e10; continue; }
  pc = 0x4c4df3; continue;
 }
 0x4c4df3 => {
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x4c4dfa); f_004c5a9a(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4c4e00); f_004c9625(cpu);
  { let v = 0x9u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  cpu.push(0x4c4e09); f_004c5afb(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x4c4e3b; continue; }
  pc = 0x4c4e10; continue;
 }
 0x4c4e10 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x8u32; cpu.push(v); }
  { let v = cpu.r32(0xd3e780u32); cpu.push(v); }
  let t = cpu.r32(0x4d50b8u32); cpu.push(0x4c4e1f); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x4c4e47; continue; }
  pc = 0x4c4e25; continue;
 }
 0x4c4e25 => {
  { cpu.sub32(cpu.r32(0x9b3d3cu32), 0x0u32); }
  if cpu.zf { pc = 0x4c4e47; continue; }
  pc = 0x4c4e2e; continue;
 }
 0x4c4e2e => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c4e34); f_004ca60f(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x4c4e4d; continue; }
  pc = 0x4c4e39; continue;
 }
 0x4c4e39 => {
  pc = 0x4c4de4; continue;
 }
 0x4c4e3b => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4c4e44); f_004cb8e0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x4c4e47; continue;
 }
 0x4c4e47 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x4c4e49; continue;
 }
 0x4c4e49 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c4e4d => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4c4e49; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c4e51(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c4e51); }
 let mut pc: u32 = 0x4c4e51;
 loop { match pc {
 0x4c4e51 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0xffffu32; cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x4fe918u32); cpu.push(v); }
  cpu.push(0x4c4e69); f_004c72c7(cpu);
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xeu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u16 = (cpu.eax as u16) & 0x7ff0u16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v = cpu.ecx; cpu.push(v); }
  { cpu.sub16((cpu.eax as u16), 0x7ff0u16); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  if !cpu.zf { pc = 0x4c4ed7; continue; }
  pc = 0x4c4e82; continue;
 }
 0x4c4e82 => {
  cpu.push(0x4c4e87); f_004c718f(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4c4eba; continue; }
  pc = 0x4c4e8d; continue;
 }
 0x4c4e8d => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4c4eac; continue; }
  pc = 0x4c4e92; continue;
 }
 0x4c4e92 => {
  { cpu.sub32(cpu.eax, 0x3u32); }
  if !cpu.zf { pc = 0x4c4eba; continue; }
  pc = 0x4c4e97; continue;
 }
 0x4c4e97 => {
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x4c4ea7); f_004c6a9c(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  pc = 0x4c4f1c; continue;
 }
 0x4c4eac => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4c4eb3); f_004c72c7(cpu);
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c4f1c; continue;
 }
 0x4c4eba => {
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf64(0x4d5390u32); cpu.set_st(0, v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0xcu32; cpu.push(v); }
  { let v = 0x8u32; cpu.push(v); }
  pc = 0x4c4f14; continue;
 }
 0x4c4ed7 => {
  cpu.push(0x4c4edc); f_004c7154(cpu);
  { let v = cpu.st(0); cpu.wf64(0xfffffff8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf64(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if !cpu.zf { pc = 0x4c4efa; continue; }
  pc = 0x4c4eec; continue;
 }
 0x4c4eec => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4c4ef3); f_004c72c7(cpu);
  { let v = cpu.rf64(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c4f1c; continue;
 }
 0x4c4efa => {
  { cpu.and8((cpu.ebx as u8), 0x20u8); }
  if !cpu.zf { pc = 0x4c4eec; continue; }
  pc = 0x4c4eff; continue;
 }
 0x4c4eff => {
  { let v = cpu.rf64(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0xcu32; cpu.push(v); }
  { let v = 0x10u32; cpu.push(v); }
  pc = 0x4c4f14; continue;
 }
 0x4c4f14 => {
  cpu.push(0x4c4f19); f_004c6af0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x1cu32); cpu.esp = v; }
  pc = 0x4c4f1c; continue;
 }
 0x4c4f1c => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c4f20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c4f20); }
 let mut pc: u32 = 0x4c4f20;
 loop { match pc {
 0x4c4f20 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { pc = 0x4c4f3b; continue; }
  pc = 0x4c4f2d; continue;
 }
 0x4c4f2d => {
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c4f35); f_004c3a16(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c5053; continue;
 }
 0x4c4f3b => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x4c4f50; continue; }
  pc = 0x4c4f42; continue;
 }
 0x4c4f42 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4c4f48); f_004c377e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c4f49; continue;
 }
 0x4c4f49 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4c5053; continue;
 }
 0x4c4f50 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.esi, 0xffffffe0u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x4c5034; continue; }
  pc = 0x4c4f5b; continue;
 }
 0x4c4f5b => {
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x4c4f62); f_004c5a9a(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4c4f68); f_004c92cf(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x4c5009; continue; }
  pc = 0x4c4f75; continue;
 }
 0x4c4f75 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x4ff1d0u32)); }
  if (!cpu.cf && !cpu.zf) { pc = 0x4c4fbf; continue; }
  pc = 0x4c4f7d; continue;
 }
 0x4c4f7d => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c4f85); f_004c9ada(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c4f90; continue; }
  pc = 0x4c4f8c; continue;
 }
 0x4c4f8c => {
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  pc = 0x4c4fbb; continue;
 }
 0x4c4f90 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c4f96); f_004c9625(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x4c4fbf; continue; }
  pc = 0x4c4f9d; continue;
 }
 0x4c4f9d => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.cf { pc = 0x4c4fa7; continue; }
  pc = 0x4c4fa5; continue;
 }
 0x4c4fa5 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x4c4fa7; continue;
 }
 0x4c4fa7 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4c4faf); f_004c9fc0(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c4fb8); f_004c92fa(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  pc = 0x4c4fbb; continue;
 }
 0x4c4fbb => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x4c4fff; continue; }
  pc = 0x4c4fbf; continue;
 }
 0x4c4fbf => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x4c4fc6; continue; }
  pc = 0x4c4fc3; continue;
 }
 0x4c4fc3 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x4c4fc6; continue;
 }
 0x4c4fc6 => {
  { let v: u32 = cpu.esi.wrapping_add(0xfu32); cpu.esi = v; }
  { let v: u32 = cpu.esi & 0xfffffff0u32; cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0xd3e780u32); cpu.push(v); }
  let t = cpu.r32(0x4d50b8u32); cpu.push(0x4c4fdb); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x4c4fff; continue; }
  pc = 0x4c4fe1; continue;
 }
 0x4c4fe1 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.cf { pc = 0x4c4feb; continue; }
  pc = 0x4c4fe9; continue;
 }
 0x4c4fe9 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x4c4feb; continue;
 }
 0x4c4feb => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4c4ff3); f_004c9fc0(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c4ffc); f_004c92fa(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  pc = 0x4c4fff; continue;
 }
 0x4c4fff => {
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x4c5006); f_004c5afb(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c5030; continue;
 }
 0x4c5009 => {
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x4c5010); f_004c5afb(cpu);
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4c5018; continue; }
  pc = 0x4c5015; continue;
 }
 0x4c5015 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x4c5018; continue;
 }
 0x4c5018 => {
  { let v: u32 = cpu.esi.wrapping_add(0xfu32); cpu.esi = v; }
  { let v: u32 = cpu.esi & 0xfffffff0u32; cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0xd3e780u32); cpu.push(v); }
  let t = cpu.r32(0x4d5160u32); cpu.push(0x4c502e); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x4c5030; continue;
 }
 0x4c5030 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x4c5051; continue; }
  pc = 0x4c5034; continue;
 }
 0x4c5034 => {
  { cpu.sub32(cpu.r32(0x9b3d3cu32), 0x0u32); }
  if cpu.zf { pc = 0x4c5051; continue; }
  pc = 0x4c503d; continue;
 }
 0x4c503d => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c5043); f_004ca60f(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4c4f50; continue; }
  pc = 0x4c504c; continue;
 }
 0x4c504c => {
  pc = 0x4c4f49; continue;
 }
 0x4c5051 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x4c5053; continue;
 }
 0x4c5053 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c5058(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c5058); }
 let mut pc: u32 = 0x4c5058;
 loop { match pc {
 0x4c5058 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x4c5060); f_004c5a9a(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c506a); f_004c92cf(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x4c5080; continue; }
  pc = 0x4c5070; continue;
 }
 0x4c5070 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v = 0x9u32; cpu.push(v); }
  { let v: u32 = cpu.sub32(cpu.esi, 0x9u32); cpu.esi = v; }
  cpu.push(0x4c507d); f_004c5afb(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c5099; continue;
 }
 0x4c5080 => {
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x4c5087); f_004c5afb(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0xd3e780u32); cpu.push(v); }
  let t = cpu.r32(0x4d5168u32); cpu.push(0x4c5097); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x4c5099; continue;
 }
 0x4c5099 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c509d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c509d); }
 let mut pc: u32 = 0x4c509d;
 loop { match pc {
 0x4c509d => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x19930520u32; cpu.edi = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), cpu.edi); }
  if cpu.zf { pc = 0x4c50b3; continue; }
  pc = 0x4c50ae; continue;
 }
 0x4c50ae => {
  cpu.push(0x4c50b3); f_004c5a1b(cpu);
  pc = 0x4c50b3; continue;
 }
 0x4c50b3 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.eax)), 0x66u8); }
  if cpu.zf { pc = 0x4c50db; continue; }
  pc = 0x4c50bc; continue;
 }
 0x4c50bc => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.esi)), 0x0u32); }
  if cpu.zf { pc = 0x4c5131; continue; }
  pc = 0x4c50c2; continue;
 }
 0x4c50c2 => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x4c5131; continue; }
  pc = 0x4c50c8; continue;
 }
 0x4c50c8 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c50d6); f_004c53f2(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  pc = 0x4c5131; continue;
 }
 0x4c50db => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.esi)), 0x0u32); }
  if cpu.zf { pc = 0x4c5131; continue; }
  pc = 0x4c50e1; continue;
 }
 0x4c50e1 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0xe06d7363u32); }
  if !cpu.zf { pc = 0x4c5115; continue; }
  pc = 0x4c50e9; continue;
 }
 0x4c50e9 => {
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.eax)), cpu.edi); }
  if (cpu.cf || cpu.zf) { pc = 0x4c5115; continue; }
  pc = 0x4c50ee; continue;
 }
 0x4c50ee => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x4c5115; continue; }
  pc = 0x4c50f8; continue;
 }
 0x4c50f8 => {
  { let v: u32 = cpu.r8(0x24u32.wrapping_add(cpu.ebp)) as u32; cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.ecx; cpu.push(0x4c5110); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  pc = 0x4c5134; continue;
 }
 0x4c5115 => {
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x24u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c512e); f_004c5138(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  pc = 0x4c5131; continue;
 }
 0x4c5131 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x4c5134; continue;
 }
 0x4c5134 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c5138(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c5138); }
 let mut pc: u32 = 0x4c5138;
 loop { match pc {
 0x4c5138 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0xffffffecu32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  if (cpu.sf != cpu.of) { pc = 0x4c5158; continue; }
  pc = 0x4c5150; continue;
 }
 0x4c5150 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x4u32.wrapping_add(cpu.ecx))); }
  if (cpu.sf != cpu.of) { pc = 0x4c515d; continue; }
  pc = 0x4c5158; continue;
 }
 0x4c5158 => {
  cpu.push(0x4c515d); f_004c5a1b(cpu);
  pc = 0x4c515d; continue;
 }
 0x4c515d => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = 0xe06d7363u32; cpu.ebx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x19930520u32; cpu.edi = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), cpu.ebx); }
  if !cpu.zf { pc = 0x4c52c0; continue; }
  pc = 0x4c5175; continue;
 }
 0x4c5175 => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.esi)), 0x3u32); }
  if !cpu.zf { pc = 0x4c51dd; continue; }
  pc = 0x4c517b; continue;
 }
 0x4c517b => {
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.esi)), cpu.edi); }
  if !cpu.zf { pc = 0x4c51dd; continue; }
  pc = 0x4c5180; continue;
 }
 0x4c5180 => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.esi)), 0x0u32); }
  if !cpu.zf { pc = 0x4c51dd; continue; }
  pc = 0x4c5186; continue;
 }
 0x4c5186 => {
  cpu.push(0x4c518b); f_004c5953(cpu);
  { cpu.sub32(cpu.r32(0x6cu32.wrapping_add(cpu.eax)), 0x0u32); }
  if cpu.zf { pc = 0x4c52bb; continue; }
  pc = 0x4c5195; continue;
 }
 0x4c5195 => {
  cpu.push(0x4c519a); f_004c5953(cpu);
  { let v: u32 = cpu.r32(0x6cu32.wrapping_add(cpu.eax)); cpu.esi = v; }
  cpu.push(0x4c51a2); f_004c5953(cpu);
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0x1u8; cpu.w8(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x4c51b4); f_004cb938(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4c51bf; continue; }
  pc = 0x4c51ba; continue;
 }
 0x4c51ba => {
  cpu.push(0x4c51bf); f_004c5a1b(cpu);
  pc = 0x4c51bf; continue;
 }
 0x4c51bf => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), cpu.ebx); }
  if !cpu.zf { pc = 0x4c52c0; continue; }
  pc = 0x4c51c7; continue;
 }
 0x4c51c7 => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.esi)), 0x3u32); }
  if !cpu.zf { pc = 0x4c51dd; continue; }
  pc = 0x4c51cd; continue;
 }
 0x4c51cd => {
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.esi)), cpu.edi); }
  if !cpu.zf { pc = 0x4c51dd; continue; }
  pc = 0x4c51d2; continue;
 }
 0x4c51d2 => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.esi)), 0x0u32); }
  if !cpu.zf { pc = 0x4c51dd; continue; }
  pc = 0x4c51d8; continue;
 }
 0x4c51d8 => {
  cpu.push(0x4c51dd); f_004c5a1b(cpu);
  pc = 0x4c51dd; continue;
 }
 0x4c51dd => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), cpu.ebx); }
  if !cpu.zf { pc = 0x4c52c0; continue; }
  pc = 0x4c51e5; continue;
 }
 0x4c51e5 => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.esi)), 0x3u32); }
  if !cpu.zf { pc = 0x4c52c0; continue; }
  pc = 0x4c51ef; continue;
 }
 0x4c51ef => {
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.esi)), cpu.edi); }
  if !cpu.zf { pc = 0x4c52c0; continue; }
  pc = 0x4c51f8; continue;
 }
 0x4c51f8 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c520f); f_004c1e9a(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x4c5214; continue;
 }
 0x4c5214 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp))); }
  if !cpu.cf { pc = 0x4c52ab; continue; }
  pc = 0x4c5220; continue;
 }
 0x4c5220 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ebx)), cpu.edi); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4c52a0; continue; }
  pc = 0x4c5224; continue;
 }
 0x4c5224 => {
  { cpu.sub32(cpu.edi, cpu.r32(0x4u32.wrapping_add(cpu.ebx))); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4c52a0; continue; }
  pc = 0x4c5229; continue;
 }
 0x4c5229 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4c529d; continue; }
  pc = 0x4c5239; continue;
 }
 0x4c5239 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4c526a; continue; }
  pc = 0x4c524b; continue;
 }
 0x4c524b => {
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c5258); f_004c5395(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4c5279; continue; }
  pc = 0x4c525f; continue;
 }
 0x4c525f => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4c524b; continue; }
  pc = 0x4c526a; continue;
 }
 0x4c526a => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)).wrapping_add(0x10u32); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4c5239; continue; }
  pc = 0x4c5277; continue;
 }
 0x4c5277 => {
  pc = 0x4c529d; continue;
 }
 0x4c5279 => {
  { let v = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x24u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c529a); f_004c5490(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x2cu32); cpu.esp = v; }
  pc = 0x4c529d; continue;
 }
 0x4c529d => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  pc = 0x4c52a0; continue;
 }
 0x4c52a0 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx.wrapping_add(0x14u32); cpu.ebx = v; }
  pc = 0x4c5214; continue;
 }
 0x4c52ab => {
  { cpu.sub8(cpu.r8(0x1cu32.wrapping_add(cpu.ebp)), 0x0u8); }
  if cpu.zf { pc = 0x4c52bb; continue; }
  pc = 0x4c52b1; continue;
 }
 0x4c52b1 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c52b9); f_004c5814(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c52bb; continue;
 }
 0x4c52bb => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c52c0 => {
  { cpu.sub8(cpu.r8(0x1cu32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x4c52e6; continue; }
  pc = 0x4c52c6; continue;
 }
 0x4c52c6 => {
  { let v = cpu.r32(0x24u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c52e1); f_004c52eb(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  pc = 0x4c52bb; continue;
 }
 0x4c52e6 => {
  pc = 0x4c59ba; continue;
 }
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
pub fn f_004c52eb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c52eb); }
 let mut pc: u32 = 0x4c52eb;
 loop { match pc {
 0x4c52eb => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4c52f7); f_004c5953(cpu);
  { cpu.sub32(cpu.r32(0x68u32.wrapping_add(cpu.eax)), 0x0u32); }
  if cpu.zf { pc = 0x4c531e; continue; }
  pc = 0x4c52fd; continue;
 }
 0x4c52fd => {
  { let v = cpu.r32(0x24u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c5317); f_004c1d6f(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4c5391; continue; }
  pc = 0x4c531e; continue;
 }
 0x4c531e => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c5335); f_004c1e9a(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x4c533a; continue;
 }
 0x4c533a => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); }
  if !cpu.cf { pc = 0x4c5391; continue; }
  pc = 0x4c5342; continue;
 }
 0x4c5342 => {
  { cpu.sub32(cpu.edi, cpu.r32(0x0u32.wrapping_add(cpu.esi))); }
  if (cpu.sf != cpu.of) { pc = 0x4c5389; continue; }
  pc = 0x4c5346; continue;
 }
 0x4c5346 => {
  { cpu.sub32(cpu.edi, cpu.r32(0x4u32.wrapping_add(cpu.esi))); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4c5389; continue; }
  pc = 0x4c534b; continue;
 }
 0x4c534b => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 4u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x4c5363; continue; }
  pc = 0x4c535d; continue;
 }
 0x4c535d => {
  { cpu.sub8(cpu.r8(0x8u32.wrapping_add(cpu.ecx)), 0x0u8); }
  if !cpu.zf { pc = 0x4c5389; continue; }
  pc = 0x4c5363; continue;
 }
 0x4c5363 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_add(0xfffffff0u32); cpu.eax = v; }
  { let v = cpu.r32(0x24u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c5386); f_004c5490(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x2cu32); cpu.esp = v; }
  pc = 0x4c5389; continue;
 }
 0x4c5389 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi.wrapping_add(0x14u32); cpu.esi = v; }
  pc = 0x4c533a; continue;
 }
 0x4c5391 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c5395(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c5395); }
 let mut pc: u32 = 0x4c5395;
 loop { match pc {
 0x4c5395 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c53ec; continue; }
  pc = 0x4c53a2; continue;
 }
 0x4c53a2 => {
  { cpu.sub8(cpu.r8(0x8u32.wrapping_add(cpu.eax)), 0x0u8); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.eax); cpu.edx = v; }
  if cpu.zf { pc = 0x4c53ec; continue; }
  pc = 0x4c53ab; continue;
 }
 0x4c53ab => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.zf { pc = 0x4c53c6; continue; }
  pc = 0x4c53b6; continue;
 }
 0x4c53b6 => {
  { let v: u32 = cpu.ecx.wrapping_add(0x8u32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x4c53c0); f_004c5b10(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4c53e8; continue; }
  pc = 0x4c53c6; continue;
 }
 0x4c53c6 => {
  { cpu.and8(cpu.r8(0x0u32.wrapping_add(cpu.esi)), 0x2u8); }
  if cpu.zf { pc = 0x4c53d0; continue; }
  pc = 0x4c53cb; continue;
 }
 0x4c53cb => {
  { cpu.and8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), 0x8u8); }
  if cpu.zf { pc = 0x4c53e8; continue; }
  pc = 0x4c53d0; continue;
 }
 0x4c53d0 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.and8((cpu.eax as u8), 0x1u8); }
  if cpu.zf { pc = 0x4c53df; continue; }
  pc = 0x4c53da; continue;
 }
 0x4c53da => {
  { cpu.and8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), 0x1u8); }
  if cpu.zf { pc = 0x4c53e8; continue; }
  pc = 0x4c53df; continue;
 }
 0x4c53df => {
  { cpu.and8((cpu.eax as u8), 0x2u8); }
  if cpu.zf { pc = 0x4c53ec; continue; }
  pc = 0x4c53e3; continue;
 }
 0x4c53e3 => {
  { cpu.and8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), 0x2u8); }
  if !cpu.zf { pc = 0x4c53ec; continue; }
  pc = 0x4c53e8; continue;
 }
 0x4c53e8 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4c53ef; continue;
 }
 0x4c53ec => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x4c53ef; continue;
 }
 0x4c53ef => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c53f2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c53f2); }
 let mut pc: u32 = 0x4c53f2;
 loop { match pc {
 0x4c53f2 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d6920u32; cpu.push(v); }
  { let v = 0x4c69c4u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  pc = 0x4c5424; continue;
 }
 0x4c5424 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x14u32.wrapping_add(cpu.ebp))); }
  if cpu.zf { pc = 0x4c547e; continue; }
  pc = 0x4c5429; continue;
 }
 0x4c5429 => {
  { cpu.sub32(cpu.esi, 0xffffffffu32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4c5433; continue; }
  pc = 0x4c542e; continue;
 }
 0x4c542e => {
  { cpu.sub32(cpu.esi, cpu.r32(0x4u32.wrapping_add(cpu.edi))); }
  if (cpu.sf != cpu.of) { pc = 0x4c5438; continue; }
  pc = 0x4c5433; continue;
 }
 0x4c5433 => {
  cpu.push(0x4c5438); f_004c5a1b(cpu);
  pc = 0x4c5438; continue;
 }
 0x4c5438 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(8))); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c5453; continue; }
  pc = 0x4c5447; continue;
 }
 0x4c5447 => {
  { let v = 0x103u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c5453); f_004c58a0(cpu);
  pc = 0x4c5453; continue;
 }
 0x4c5453 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c5473; continue;
 }
 0x4c5473 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(8))); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c5424; continue;
 }
 0x4c547e => {
  { let v: u32 = cpu.esi; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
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
pub fn f_004c5459(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c5459); }
 let mut pc: u32 = 0x4c5459;
 loop { match pc {
 0x4c5459 => {
  { let v = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c5461); f_004c22a0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c5463(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c5463); }
 let mut pc: u32 = 0x4c5463;
 loop { match pc {
 0x4c5424 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x14u32.wrapping_add(cpu.ebp))); }
  if cpu.zf { pc = 0x4c547e; continue; }
  pc = 0x4c5429; continue;
 }
 0x4c5429 => {
  { cpu.sub32(cpu.esi, 0xffffffffu32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4c5433; continue; }
  pc = 0x4c542e; continue;
 }
 0x4c542e => {
  { cpu.sub32(cpu.esi, cpu.r32(0x4u32.wrapping_add(cpu.edi))); }
  if (cpu.sf != cpu.of) { pc = 0x4c5438; continue; }
  pc = 0x4c5433; continue;
 }
 0x4c5433 => {
  cpu.push(0x4c5438); f_004c5a1b(cpu);
  pc = 0x4c5438; continue;
 }
 0x4c5438 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(8))); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c5453; continue; }
  pc = 0x4c5447; continue;
 }
 0x4c5447 => {
  { let v = 0x103u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c5453); f_004c58a0(cpu);
  pc = 0x4c5453; continue;
 }
 0x4c5453 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c5473; continue;
 }
 0x4c5463 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  pc = 0x4c5473; continue;
 }
 0x4c5473 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(8))); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c5424; continue;
 }
 0x4c547e => {
  { let v: u32 = cpu.esi; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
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
pub fn f_004c5490(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c5490); }
 let mut pc: u32 = 0x4c5490;
 loop { match pc {
 0x4c5490 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  if cpu.zf { pc = 0x4c54b2; continue; }
  pc = 0x4c54a2; continue;
 }
 0x4c54a2 => {
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c54af); f_004c5650(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x4c54b2; continue;
 }
 0x4c54b2 => {
  { cpu.sub32(cpu.r32(0x2cu32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  if !cpu.zf { pc = 0x4c54be; continue; }
  pc = 0x4c54bb; continue;
 }
 0x4c54bb => {
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x4c54c1; continue;
 }
 0x4c54be => {
  { let v = cpu.r32(0x2cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  pc = 0x4c54c1; continue;
 }
 0x4c54c1 => {
  cpu.push(0x4c54c6); f_004c1c71(cpu);
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4c54d7); f_004c53f2(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = 0x100u32; cpu.push(v); }
  { let v = cpu.r32(0x28u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c54f8); f_004c550b(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x2cu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c5506; continue; }
  pc = 0x4c54ff; continue;
 }
 0x4c54ff => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c5506); f_004c1c2f(cpu);
  pc = 0x4c5506; continue;
 }
 0x4c5506 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c550b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c550b); }
 let mut pc: u32 = 0x4c550b;
 loop { match pc {
 0x4c550b => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d6930u32; cpu.push(v); }
  { let v = 0x4c69c4u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x1cu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x4c5549); f_004c5953(cpu);
  { let v: u32 = cpu.r32(0x6cu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x4c5554); f_004c5953(cpu);
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x4c555f); f_004c5953(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x6cu32.wrapping_add(cpu.eax), v); }
  cpu.push(0x4c556a); f_004c5953(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x70u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c558b); f_004c1cf6(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.or32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x4c559e); f_004c55d8(cpu);
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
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
pub fn f_004c5567(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c5567); }
 let mut pc: u32 = 0x4c5567;
 loop { match pc {
 0x4c54f4 => {
  { let v: u32 = cpu.adc32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.eax))); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.esp.wrapping_add(0x2cu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c5506; continue; }
  pc = 0x4c54ff; continue;
 }
 0x4c54ff => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c5506); f_004c1c2f(cpu);
  pc = 0x4c5506; continue;
 }
 0x4c5506 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c5567 => {
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.eax))); cpu.eax = v; }
  { let v: u8 = cpu.add8(cpu.r8(0x4889104du32.wrapping_add(cpu.ebx)), (cpu.ecx as u8)); cpu.w8(0x4889104du32.wrapping_add(cpu.ebx), v); }
  if cpu.of { pc = 0x4c54f4; continue; }
  pc = 0x4c5571; continue;
 }
 0x4c5571 => {
  { cpu.df = false; }
  { let v: u8 = ((cpu.ebx >> 8) as u8).wrapping_add((cpu.eax as u8)); cpu.ebx = (cpu.ebx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { cpu.df = false; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c558b); f_004c1cf6(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.or32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x4c559e); f_004c55d8(cpu);
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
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
pub fn f_004c55b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c55b0); }
 let mut pc: u32 = 0x4c55b0;
 loop { match pc {
 0x4c55b0 => {
  { let v = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c55b8); f_004c5626(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c55ba(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c55ba); }
 let mut pc: u32 = 0x4c55ba;
 loop { match pc {
 0x4c55a1 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c55ba => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c55cc); f_004c1f5a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4c55a1; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c55d2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c55d2); }
 let mut pc: u32 = 0x4c55d2;
 loop { match pc {
 0x4c55d2 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  f_004c55d8(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c55d8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c55d8); }
 let mut pc: u32 = 0x4c55d8;
 loop { match pc {
 0x4c55d8 => {
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.esi), v); }
  cpu.push(0x4c55e3); f_004c5953(cpu);
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x6cu32.wrapping_add(cpu.eax), v); }
  cpu.push(0x4c55ee); f_004c5953(cpu);
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x70u32.wrapping_add(cpu.eax), v); }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), 0xe06d7363u32); }
  if !cpu.zf { pc = 0x4c5625; continue; }
  pc = 0x4c55fc; continue;
 }
 0x4c55fc => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.edi)), 0x3u32); }
  if !cpu.zf { pc = 0x4c5625; continue; }
  pc = 0x4c5602; continue;
 }
 0x4c5602 => {
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.edi)), 0x19930520u32); }
  if !cpu.zf { pc = 0x4c5625; continue; }
  pc = 0x4c560b; continue;
 }
 0x4c560b => {
  { cpu.sub32(cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x4c5625; continue; }
  pc = 0x4c5611; continue;
 }
 0x4c5611 => {
  { cpu.sub32(cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x4c5625; continue; }
  pc = 0x4c5617; continue;
 }
 0x4c5617 => {
  cpu.push(0x4c561c); f_004c1fc2(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4c5623); f_004c5814(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c5625; continue;
 }
 0x4c5625 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c5626(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c5626); }
 let mut pc: u32 = 0x4c5626;
 loop { match pc {
 0x4c5626 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0xe06d7363u32); }
  if !cpu.zf { pc = 0x4c564d; continue; }
  pc = 0x4c5634; continue;
 }
 0x4c5634 => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.eax)), 0x3u32); }
  if !cpu.zf { pc = 0x4c564d; continue; }
  pc = 0x4c563a; continue;
 }
 0x4c563a => {
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.eax)), 0x19930520u32); }
  if !cpu.zf { pc = 0x4c564d; continue; }
  pc = 0x4c5643; continue;
 }
 0x4c5643 => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.eax)), 0x0u32); }
  if !cpu.zf { pc = 0x4c564d; continue; }
  pc = 0x4c5649; continue;
 }
 0x4c5649 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c564d => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c5650(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c5650); }
 let mut pc: u32 = 0x4c5650;
 loop { match pc {
 0x4c5650 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d6948u32; cpu.push(v); }
  { let v = 0x4c69c4u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c57f9; continue; }
  pc = 0x4c5684; continue;
 }
 0x4c5684 => {
  { cpu.sub8(cpu.r8(0x8u32.wrapping_add(cpu.eax)), 0x0u8); }
  if cpu.zf { pc = 0x4c57f9; continue; }
  pc = 0x4c568e; continue;
 }
 0x4c568e => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c57f9; continue; }
  pc = 0x4c5699; continue;
 }
 0x4c5699 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(1)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.and8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), 0x8u8); }
  if cpu.zf { pc = 0x4c56ed; continue; }
  pc = 0x4c56a9; continue;
 }
 0x4c56a9 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x4c56b6); f_004cb938(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c57f0; continue; }
  pc = 0x4c56c0; continue;
 }
 0x4c56c0 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4c56c8); f_004cb954(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c57f0; continue; }
  pc = 0x4c56d2; continue;
 }
 0x4c56d2 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x8u32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  pc = 0x4c56de; continue;
 }
 0x4c56de => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c56e4); f_004c587b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x4c57f5; continue;
 }
 0x4c56ed => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { cpu.and8(cpu.r8(0x0u32.wrapping_add(cpu.esi)), 0x1u8); }
  if cpu.zf { pc = 0x4c5747; continue; }
  pc = 0x4c56f5; continue;
 }
 0x4c56f5 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebx)); cpu.push(v); }
  cpu.push(0x4c5702); f_004cb938(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c57f0; continue; }
  pc = 0x4c570c; continue;
 }
 0x4c570c => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4c5714); f_004cb954(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c57f0; continue; }
  pc = 0x4c571e; continue;
 }
 0x4c571e => {
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebx)); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4c572a); f_004c2c00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.esi)), 0x4u32); }
  if !cpu.zf { pc = 0x4c57f5; continue; }
  pc = 0x4c5737; continue;
 }
 0x4c5737 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c57f5; continue; }
  pc = 0x4c5741; continue;
 }
 0x4c5741 => {
  { let v: u32 = cpu.esi.wrapping_add(0x8u32); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  pc = 0x4c56de; continue;
 }
 0x4c5747 => {
  { cpu.sub32(cpu.r32(0x18u32.wrapping_add(cpu.esi)), 0x0u32); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebx)); cpu.push(v); }
  if !cpu.zf { pc = 0x4c578f; continue; }
  pc = 0x4c5755; continue;
 }
 0x4c5755 => {
  cpu.push(0x4c575a); f_004cb938(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c57f0; continue; }
  pc = 0x4c5764; continue;
 }
 0x4c5764 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4c576c); f_004cb954(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c57f0; continue; }
  pc = 0x4c5772; continue;
 }
 0x4c5772 => {
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v: u32 = cpu.esi.wrapping_add(0x8u32); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebx)); cpu.push(v); }
  cpu.push(0x4c5781); f_004c587b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4c578a); f_004c2c00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x4c57f5; continue;
 }
 0x4c578f => {
  cpu.push(0x4c5794); f_004cb938(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c57f0; continue; }
  pc = 0x4c579a; continue;
 }
 0x4c579a => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4c57a2); f_004cb954(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c57f0; continue; }
  pc = 0x4c57a8; continue;
 }
 0x4c57a8 => {
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x4c57b0); f_004cb970(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c57f0; continue; }
  pc = 0x4c57b5; continue;
 }
 0x4c57b5 => {
  { cpu.and8(cpu.r8(0x0u32.wrapping_add(cpu.esi)), 0x4u8); }
  if cpu.zf { pc = 0x4c57d6; continue; }
  pc = 0x4c57ba; continue;
 }
 0x4c57ba => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebx)); cpu.push(v); }
  cpu.push(0x4c57c8); f_004c587b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4c57d4); f_004c1c6a(cpu);
  pc = 0x4c57f5; continue;
 }
 0x4c57d6 => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebx)); cpu.push(v); }
  cpu.push(0x4c57e2); f_004c587b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4c57ee); f_004c1c63(cpu);
  pc = 0x4c57f5; continue;
 }
 0x4c57f0 => {
  cpu.push(0x4c57f5); f_004c5a1b(cpu);
  pc = 0x4c57f5; continue;
 }
 0x4c57f5 => {
  { let v: u32 = cpu.or32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c57f9; continue;
 }
 0x4c57f9 => {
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
pub fn f_004c5808(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c5808); }
 let mut pc: u32 = 0x4c5808;
 loop { match pc {
 0x4c5808 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c580c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c580c); }
 let mut pc: u32 = 0x4c580c;
 loop { match pc {
 0x4c580c => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esp = v; }
  pc = 0x4c59ba; continue;
 }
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
pub fn f_004c5814(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c5814); }
 let mut pc: u32 = 0x4c5814;
 loop { match pc {
 0x4c5814 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d6958u32; cpu.push(v); }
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
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c585b; continue; }
  pc = 0x4c5840; continue;
 }
 0x4c5840 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x4c585b; continue; }
  pc = 0x4c584a; continue;
 }
 0x4c584a => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.push(v); }
  cpu.push(0x4c5857); f_004c1c63(cpu);
  { let v: u32 = cpu.or32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c585b; continue;
 }
 0x4c585b => {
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
pub fn f_004c586a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c586a); }
 let mut pc: u32 = 0x4c586a;
 loop { match pc {
 0x4c586a => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub8(cpu.r8(0xcu32.wrapping_add(cpu.ebp)), (cpu.eax as u8)); }
  { let v: u8 = (!cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c5873(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c5873); }
 let mut pc: u32 = 0x4c5873;
 loop { match pc {
 0x4c5873 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esp = v; }
  pc = 0x4c59ba; continue;
 }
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
pub fn f_004c587b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c587b); }
 let mut pc: u32 = 0x4c587b;
 loop { match pc {
 0x4c587b => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if (cpu.sf != cpu.of) { pc = 0x4c589c; continue; }
  pc = 0x4c588f; continue;
 }
 0x4c588f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(1))); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edx); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.ecx); cpu.eax = v; }
  pc = 0x4c589c; continue;
 }
 0x4c589c => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c58a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c58a0); }
 let mut pc: u32 = 0x4c58a0;
 loop { match pc {
 0x4c58a0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0xcu32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ebp = v; }
  cpu.push(0x4c58c3); f_004c1fe5(cpu);
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.eax; cpu.push(0x4c58c7); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ebp = v; }
  { cpu.sub32(cpu.ecx, 0x100u32); }
  if !cpu.zf { pc = 0x4c58df; continue; }
  pc = 0x4c58da; continue;
 }
 0x4c58da => {
  { let v: u32 = 0x2u32; cpu.ecx = v; }
  pc = 0x4c58df; continue;
 }
 0x4c58df => {
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x4c58e5); f_004c1fe5(cpu);
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c58ec(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c58ec); }
 let mut pc: u32 = 0x4c58ec;
 loop { match pc {
 0x4c58ec => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c58f2); f_004c5a71(cpu);
  let t = cpu.r32(0x4d515cu32); cpu.push(0x4c58f8); cpu.call(t);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.eax; cpu.w32(0x4fe920u32, v); }
  if cpu.zf { pc = 0x4c593c; continue; }
  pc = 0x4c5902; continue;
 }
 0x4c5902 => {
  { let v = 0x74u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x4c590b); f_004c4dc4(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x4c593c; continue; }
  pc = 0x4c5913; continue;
 }
 0x4c5913 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x4fe920u32); cpu.push(v); }
  let t = cpu.r32(0x4d5154u32); cpu.push(0x4c5920); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c593c; continue; }
  pc = 0x4c5924; continue;
 }
 0x4c5924 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c592a); f_004c5940(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  let t = cpu.r32(0x4d5158u32); cpu.push(0x4c5931); cpu.call(t);
  { let v: u32 = cpu.or32(cpu.r32(0x4u32.wrapping_add(cpu.esi)), 0xffffffffu32); cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c593c => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c5940(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c5940); }
 let mut pc: u32 = 0x4c5940;
 loop { match pc {
 0x4c5940 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x4ff330u32; cpu.w32(0x50u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x1u32; cpu.w32(0x14u32.wrapping_add(cpu.eax), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c5953(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c5953); }
 let mut pc: u32 = 0x4c5953;
 loop { match pc {
 0x4c5953 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x4d50acu32); cpu.push(0x4c595b); cpu.call(t);
  { let v = cpu.r32(0x4fe920u32); cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  let t = cpu.r32(0x4d5150u32); cpu.push(0x4c5969); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x4c59ae; continue; }
  pc = 0x4c596f; continue;
 }
 0x4c596f => {
  { let v = 0x74u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x4c5978); f_004c4dc4(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x4c59a6; continue; }
  pc = 0x4c5980; continue;
 }
 0x4c5980 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x4fe920u32); cpu.push(v); }
  let t = cpu.r32(0x4d5154u32); cpu.push(0x4c598d); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c59a6; continue; }
  pc = 0x4c5991; continue;
 }
 0x4c5991 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c5997); f_004c5940(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  let t = cpu.r32(0x4d5158u32); cpu.push(0x4c599e); cpu.call(t);
  { let v: u32 = cpu.or32(cpu.r32(0x4u32.wrapping_add(cpu.esi)), 0xffffffffu32); cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x4c59ae; continue;
 }
 0x4c59a6 => {
  { let v = 0x10u32; cpu.push(v); }
  cpu.push(0x4c59ad); f_004c4d7b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c59ae; continue;
 }
 0x4c59ae => {
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x4d514cu32); cpu.push(0x4c59b5); cpu.call(t);
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c5a02(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c5a02); }
 let mut pc: u32 = 0x4c5a02;
 loop { match pc {
 0x4c5a02 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c5a06(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c5a06); }
 let mut pc: u32 = 0x4c5a06;
 loop { match pc {
 0x4c5a06 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.or32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x4c5a16); f_004c5a16(cpu);
  f_004c5a16(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c5a16(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c5a16); }
 let mut pc: u32 = 0x4c5a16;
 loop { match pc {
 0x4c5a16 => {
  pc = 0x4cb988; continue;
 }
 0x4cb988 => {
  { let v = 0xau32; cpu.push(v); }
  cpu.push(0x4cb98f); f_004cb78c(cpu);
  { let v = 0x16u32; cpu.push(v); }
  cpu.push(0x4cb996); f_004caf8c(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = 0x3u32; cpu.push(v); }
  cpu.push(0x4cb99f); f_004c48d5(cpu);
  f_004cb99f(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c5a1b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c5a1b); }
 let mut pc: u32 = 0x4c5a1b;
 loop { match pc {
 0x4c5a1b => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d6980u32; cpu.push(v); }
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
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4fe924u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c5a63; continue; }
  pc = 0x4c5a4d; continue;
 }
 0x4c5a4d => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  let t = cpu.eax; cpu.push(0x4c5a56); cpu.call(t);
  pc = 0x4c5a5f; continue;
 }
 0x4c5a5f => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c5a63; continue;
 }
 0x4c5a63 => {
  { let v: u32 = cpu.or32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x4c5a6c); f_004c5a6c(cpu);
  f_004c5a6c(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c5a58(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c5a58); }
 let mut pc: u32 = 0x4c5a58;
 loop { match pc {
 0x4c5a58 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c5a5c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c5a5c); }
 let mut pc: u32 = 0x4c5a5c;
 loop { match pc {
 0x4c5a5c => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.or32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x4c5a6c); f_004c5a6c(cpu);
  f_004c5a6c(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c5a6c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c5a6c); }
 let mut pc: u32 = 0x4c5a6c;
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
 0x4c5a6c => {
  pc = 0x4c59ba; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c5a71(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c5a71); }
 let mut pc: u32 = 0x4c5a71;
 loop { match pc {
 0x4c5a71 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4d5144u32); cpu.esi = v; }
  { let v = cpu.r32(0x4fe96cu32); cpu.push(v); }
  let t = cpu.esi; cpu.push(0x4c5a80); cpu.call(t);
  { let v = cpu.r32(0x4fe95cu32); cpu.push(v); }
  let t = cpu.esi; cpu.push(0x4c5a88); cpu.call(t);
  { let v = cpu.r32(0x4fe94cu32); cpu.push(v); }
  let t = cpu.esi; cpu.push(0x4c5a90); cpu.call(t);
  { let v = cpu.r32(0x4fe92cu32); cpu.push(v); }
  let t = cpu.esi; cpu.push(0x4c5a98); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c5a9a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c5a9a); }
 let mut pc: u32 = 0x4c5a9a;
 loop { match pc {
 0x4c5a9a => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.sub32(cpu.r32(0x4fe928u32.wrapping_add(cpu.eax.wrapping_mul(4))), 0x0u32); }
  { let v: u32 = 0x4fe928u32.wrapping_add(cpu.eax.wrapping_mul(4)); cpu.esi = v; }
  if !cpu.zf { pc = 0x4c5af0; continue; }
  pc = 0x4c5ab2; continue;
 }
 0x4c5ab2 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x18u32; cpu.push(v); }
  cpu.push(0x4c5aba); f_004c3a16(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x4c5ac9; continue; }
  pc = 0x4c5ac1; continue;
 }
 0x4c5ac1 => {
  { let v = 0x11u32; cpu.push(v); }
  cpu.push(0x4c5ac8); f_004c4d7b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c5ac9; continue;
 }
 0x4c5ac9 => {
  { let v = 0x11u32; cpu.push(v); }
  cpu.push(0x4c5ad0); f_004c5a9a(cpu);
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), 0x0u32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.zf { pc = 0x4c5ae1; continue; }
  pc = 0x4c5ad7; continue;
 }
 0x4c5ad7 => {
  let t = cpu.r32(0x4d5144u32); cpu.push(0x4c5add); cpu.call(t);
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x4c5ae7; continue;
 }
 0x4c5ae1 => {
  cpu.push(0x4c5ae6); f_004c377e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c5ae7; continue;
 }
 0x4c5ae7 => {
  { let v = 0x11u32; cpu.push(v); }
  cpu.push(0x4c5aee); f_004c5afb(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x4c5af0; continue;
 }
 0x4c5af0 => {
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.push(v); }
  let t = cpu.r32(0x4d51bcu32); cpu.push(0x4c5af8); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c5afb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c5afb); }
 let mut pc: u32 = 0x4c5afb;
 loop { match pc {
 0x4c5afb => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.r32(0x4fe928u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.push(v); }
  let t = cpu.r32(0x4d5134u32); cpu.push(0x4c5b0e); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c5b10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c5b10); }
 let mut pc: u32 = 0x4c5b10;
 loop { match pc {
 0x4c5b10 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.edx, 0x3u32); }
  if !cpu.zf { pc = 0x4c5b5c; continue; }
  pc = 0x4c5b20; continue;
 }
 0x4c5b20 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.sub8((cpu.eax as u8), cpu.r8(0x0u32.wrapping_add(cpu.ecx))); }
  if !cpu.zf { pc = 0x4c5b54; continue; }
  pc = 0x4c5b26; continue;
 }
 0x4c5b26 => {
  { let v: u8 = cpu.or8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x4c5b50; continue; }
  pc = 0x4c5b2a; continue;
 }
 0x4c5b2a => {
  { cpu.sub8(((cpu.eax >> 8) as u8), cpu.r8(0x1u32.wrapping_add(cpu.ecx))); }
  if !cpu.zf { pc = 0x4c5b54; continue; }
  pc = 0x4c5b2f; continue;
 }
 0x4c5b2f => {
  { let v: u8 = cpu.or8(((cpu.eax >> 8) as u8), ((cpu.eax >> 8) as u8)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  if cpu.zf { pc = 0x4c5b50; continue; }
  pc = 0x4c5b33; continue;
 }
 0x4c5b33 => {
  { let v: u32 = cpu.shr32(cpu.eax, 16u32); cpu.eax = v; }
  { cpu.sub8((cpu.eax as u8), cpu.r8(0x2u32.wrapping_add(cpu.ecx))); }
  if !cpu.zf { pc = 0x4c5b54; continue; }
  pc = 0x4c5b3b; continue;
 }
 0x4c5b3b => {
  { let v: u8 = cpu.or8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x4c5b50; continue; }
  pc = 0x4c5b3f; continue;
 }
 0x4c5b3f => {
  { cpu.sub8(((cpu.eax >> 8) as u8), cpu.r8(0x3u32.wrapping_add(cpu.ecx))); }
  if !cpu.zf { pc = 0x4c5b54; continue; }
  pc = 0x4c5b44; continue;
 }
 0x4c5b44 => {
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x4u32); cpu.edx = v; }
  { let v: u8 = cpu.or8(((cpu.eax >> 8) as u8), ((cpu.eax >> 8) as u8)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  if !cpu.zf { pc = 0x4c5b20; continue; }
  pc = 0x4c5b4e; continue;
 }
 0x4c5b4e => {
  { let v: u32 = cpu.edi; cpu.edi = v; }
  pc = 0x4c5b50; continue;
 }
 0x4c5b50 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c5b54 => {
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c5b5c => {
  { cpu.and32(cpu.edx, 0x1u32); }
  if cpu.zf { pc = 0x4c5b78; continue; }
  pc = 0x4c5b64; continue;
 }
 0x4c5b64 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { cpu.sub8((cpu.eax as u8), cpu.r8(0x0u32.wrapping_add(cpu.ecx))); }
  if !cpu.zf { pc = 0x4c5b54; continue; }
  pc = 0x4c5b6b; continue;
 }
 0x4c5b6b => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u8 = cpu.or8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x4c5b50; continue; }
  pc = 0x4c5b70; continue;
 }
 0x4c5b70 => {
  { cpu.and32(cpu.edx, 0x2u32); }
  if cpu.zf { pc = 0x4c5b20; continue; }
  pc = 0x4c5b78; continue;
 }
 0x4c5b78 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.edx)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.edx.wrapping_add(0x2u32); cpu.edx = v; }
  { cpu.sub8((cpu.eax as u8), cpu.r8(0x0u32.wrapping_add(cpu.ecx))); }
  if !cpu.zf { pc = 0x4c5b54; continue; }
  pc = 0x4c5b82; continue;
 }
 0x4c5b82 => {
  { let v: u8 = cpu.or8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x4c5b50; continue; }
  pc = 0x4c5b86; continue;
 }
 0x4c5b86 => {
  { cpu.sub8(((cpu.eax >> 8) as u8), cpu.r8(0x1u32.wrapping_add(cpu.ecx))); }
  if !cpu.zf { pc = 0x4c5b54; continue; }
  pc = 0x4c5b8b; continue;
 }
 0x4c5b8b => {
  { let v: u8 = cpu.or8(((cpu.eax >> 8) as u8), ((cpu.eax >> 8) as u8)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  if cpu.zf { pc = 0x4c5b50; continue; }
  pc = 0x4c5b8f; continue;
 }
 0x4c5b8f => {
  { let v: u32 = cpu.ecx.wrapping_add(0x2u32); cpu.ecx = v; }
  pc = 0x4c5b20; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c5b94(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c5b94); }
 let mut pc: u32 = 0x4c5b94;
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
 0x4c5b94 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0xe06d7363u32); }
  if !cpu.zf { pc = 0x4c5bb7; continue; }
  pc = 0x4c5ba3; continue;
 }
 0x4c5ba3 => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.eax)), 0x3u32); }
  if !cpu.zf { pc = 0x4c5bb7; continue; }
  pc = 0x4c5ba9; continue;
 }
 0x4c5ba9 => {
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.eax)), 0x19930520u32); }
  if !cpu.zf { pc = 0x4c5bb7; continue; }
  pc = 0x4c5bb2; continue;
 }
 0x4c5bb2 => {
  pc = 0x4c59ba; continue;
 }
 0x4c5bb7 => {
  { let v: u32 = cpu.r32(0x9b3c18u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c5bd4; continue; }
  pc = 0x4c5bc0; continue;
 }
 0x4c5bc0 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c5bc6); f_004cb970(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x4c5bd4; continue; }
  pc = 0x4c5bcb; continue;
 }
 0x4c5bcb => {
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x9b3c18u32); cpu.push(0x4c5bd2); cpu.call(t);
  pc = 0x4c5bd6; continue;
 }
 0x4c5bd4 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4c5bd6; continue;
 }
 0x4c5bd6 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c5bda(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c5bda); }
 let mut pc: u32 = 0x4c5bda;
 loop { match pc {
 0x4c5bda => {
  { let v = 0x4c5b94u32; cpu.push(v); }
  let t = cpu.r32(0x4d512cu32); cpu.push(0x4c5be5); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x9b3c18u32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c5beb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c5beb); }
 let mut pc: u32 = 0x4c5beb;
 loop { match pc {
 0x4c5beb => {
  { let v = cpu.r32(0x9b3c18u32); cpu.push(v); }
  let t = cpu.r32(0x4d512cu32); cpu.push(0x4c5bf7); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c5bf8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c5bf8); }
 let mut pc: u32 = 0x4c5bf8;
 loop { match pc {
 0x4c5bf8 => {
  { let v = 0x30000u32; cpu.push(v); }
  { let v = 0x10000u32; cpu.push(v); }
  cpu.push(0x4c5c07); f_004c4a18(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c5c48(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c5c48); }
 let mut pc: u32 = 0x4c5c48;
 loop { match pc {
 0x4c5c0a => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.sub32(cpu.esp, 0x18u32); cpu.esp = v; }
  { let v = cpu.rf64(0x4d69a0u32); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf64(0xfffffff8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf64(0x4d6998u32); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf64(0xfffffff0u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf64(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(0) / cpu.rf64(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf64(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.set_st(0, v); }
  { let v = cpu.rf64(0xfffffff0u32.wrapping_add(cpu.ebp)) - cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf64(0xffffffe8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf64(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x4d5390u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if (cpu.cf || cpu.zf) { pc = 0x4c5c44; continue; }
  pc = 0x4c5c3f; continue;
 }
 0x4c5c3f => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c5c44 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c5c48 => {
  { let v = 0x4d69c4u32; cpu.push(v); }
  let t = cpu.r32(0x4d5170u32); cpu.push(0x4c5c53); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c5c6c; continue; }
  pc = 0x4c5c57; continue;
 }
 0x4c5c57 => {
  { let v = 0x4d69a8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4d5084u32); cpu.push(0x4c5c63); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c5c6c; continue; }
  pc = 0x4c5c67; continue;
 }
 0x4c5c67 => {
  { let v = 0x0u32; cpu.push(v); }
  let t = cpu.eax; cpu.push(0x4c5c6b); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c5c6c => {
  pc = 0x4c5c0a; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c5c71(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c5c71); }
 let mut pc: u32 = 0x4c5c71;
 loop { match pc {
 0x4c5c71 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) as i8 as i32 as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c5c7f); f_004c276e(cpu);
  { cpu.sub32(cpu.eax, 0x65u32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x4c5cb1; continue; }
  pc = 0x4c5c85; continue;
 }
 0x4c5c85 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x4fed4cu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4c5c9e; continue; }
  pc = 0x4c5c8f; continue;
 }
 0x4c5c8f => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) as i8 as i32 as u32; cpu.eax = v; }
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c5c9a); f_004c7e7b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c5cad; continue;
 }
 0x4c5c9e => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4feb40u32); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x4u32; cpu.eax = v; }
  pc = 0x4c5cad; continue;
 }
 0x4c5cad => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4c5c85; continue; }
  pc = 0x4c5cb1; continue;
 }
 0x4c5cb1 => {
  { let v: u8 = cpu.r8(0x4fed50u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x4c5cbc; continue;
 }
 0x4c5cbc => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.ecx as u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x4c5cbc; continue; }
  pc = 0x4c5cc9; continue;
 }
 0x4c5cc9 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c5ccb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c5ccb); }
 let mut pc: u32 = 0x4c5ccb;
 loop { match pc {
 0x4c5ccb => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x4fed50u32); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x4c5ce7; continue; }
  pc = 0x4c5cdb; continue;
 }
 0x4c5cdb => {
  { cpu.sub8((cpu.ecx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x4c5ce7; continue; }
  pc = 0x4c5cdf; continue;
 }
 0x4c5cdf => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x4c5cdb; continue; }
  pc = 0x4c5ce7; continue;
 }
 0x4c5ce7 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x4c5d18; continue; }
  pc = 0x4c5cee; continue;
 }
 0x4c5cee => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x4c5d01; continue; }
  pc = 0x4c5cf4; continue;
 }
 0x4c5cf4 => {
  { cpu.sub8((cpu.ecx as u8), 0x65u8); }
  if cpu.zf { pc = 0x4c5d01; continue; }
  pc = 0x4c5cf9; continue;
 }
 0x4c5cf9 => {
  { cpu.sub8((cpu.ecx as u8), 0x45u8); }
  if cpu.zf { pc = 0x4c5d01; continue; }
  pc = 0x4c5cfe; continue;
 }
 0x4c5cfe => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x4c5cee; continue;
 }
 0x4c5d01 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  pc = 0x4c5d03; continue;
 }
 0x4c5d03 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x30u8); }
  if cpu.zf { pc = 0x4c5d03; continue; }
  pc = 0x4c5d09; continue;
 }
 0x4c5d09 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.edx as u8)); }
  if !cpu.zf { pc = 0x4c5d0e; continue; }
  pc = 0x4c5d0d; continue;
 }
 0x4c5d0d => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  pc = 0x4c5d0e; continue;
 }
 0x4c5d0e => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  if !cpu.zf { pc = 0x4c5d0e; continue; }
  pc = 0x4c5d18; continue;
 }
 0x4c5d18 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c5d19(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c5d19); }
 let mut pc: u32 = 0x4c5d19;
 loop { match pc {
 0x4c5d19 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.rf64(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x4d5738u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if cpu.cf { pc = 0x4c5d2e; continue; }
  pc = 0x4c5d2a; continue;
 }
 0x4c5d2a => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c5d2e => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c5d31(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c5d31); }
 let mut pc: u32 = 0x4c5d31;
 loop { match pc {
 0x4c5d31 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  if cpu.zf { pc = 0x4c5d5a; continue; }
  pc = 0x4c5d3f; continue;
 }
 0x4c5d3f => {
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c5d48); f_004cbd31(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c5d5a => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c5d63); f_004cbd5e(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c5d6f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c5d6f); }
 let mut pc: u32 = 0x4c5d6f;
 loop { match pc {
 0x4c5d6f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x28u32); cpu.esp = v; }
  { let v: u32 = 0xffffffd8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.rf64(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x4c5d8d); f_004cbe02(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)), 0x2du32); }
  { let v: u8 = (cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u8 = ((!cpu.zf && cpu.sf == cpu.of)) as u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edx); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x4c5db5); f_004cbd8b(cpu);
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c5dc7); f_004c5dd0(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x30u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c5dd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c5dd0); }
 let mut pc: u32 = 0x4c5dd0;
 loop { match pc {
 0x4c5dd0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub8(cpu.r8(0x18u32.wrapping_add(cpu.ebp)), (cpu.ebx as u8)); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  if cpu.zf { pc = 0x4c5dfe; continue; }
  pc = 0x4c5de3; continue;
 }
 0x4c5de3 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), cpu.ebx); }
  { let v: u8 = ((!cpu.zf && cpu.sf == cpu.of)) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), 0x2du32); }
  { let v: u8 = (cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c5dfc); f_004c6072(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c5dfe; continue;
 }
 0x4c5dfe => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), 0x2du32); }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  if !cpu.zf { pc = 0x4c5e0b; continue; }
  pc = 0x4c5e05; continue;
 }
 0x4c5e05 => {
  { let v: u8 = 0x2du8; cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = 0x1u32.wrapping_add(cpu.edi); cpu.eax = v; }
  pc = 0x4c5e0b; continue;
 }
 0x4c5e0b => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4c5e22; continue; }
  pc = 0x4c5e10; continue;
 }
 0x4c5e10 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x4fed50u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4c5e22; continue;
 }
 0x4c5e22 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.sub8(cpu.r8(0x18u32.wrapping_add(cpu.ebp)), (cpu.ebx as u8)); }
  { let v = 0x4d69d0u32; cpu.push(v); }
  { let v: u8 = (cpu.zf) as u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x4c5e3a); f_004ca6c0(cpu);
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), cpu.ebx); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  if cpu.zf { pc = 0x4c5e46; continue; }
  pc = 0x4c5e43; continue;
 }
 0x4c5e43 => {
  { let v: u8 = 0x45u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x4c5e46; continue;
 }
 0x4c5e46 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x30u8); }
  if cpu.zf { pc = 0x4c5e8b; continue; }
  pc = 0x4c5e4f; continue;
 }
 0x4c5e4f => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  if !cpu.sf { pc = 0x4c5e5a; continue; }
  pc = 0x4c5e55; continue;
 }
 0x4c5e55 => {
  { let v: u32 = cpu.neg32(cpu.ebx); cpu.ebx = v; }
  { let v: u8 = 0x2du8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x4c5e5a; continue;
 }
 0x4c5e5a => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.ebx, 0x64u32); }
  if (cpu.sf != cpu.of) { pc = 0x4c5e71; continue; }
  pc = 0x4c5e60; continue;
 }
 0x4c5e60 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v = 0x64u32; cpu.push(v); }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v = cpu.esi; cpu.idiv32(v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.esi; cpu.idiv32(v); }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  pc = 0x4c5e71; continue;
 }
 0x4c5e71 => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.ebx, 0xau32); }
  if (cpu.sf != cpu.of) { pc = 0x4c5e88; continue; }
  pc = 0x4c5e77; continue;
 }
 0x4c5e77 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v = 0xau32; cpu.push(v); }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v = cpu.esi; cpu.idiv32(v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.esi; cpu.idiv32(v); }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  pc = 0x4c5e88; continue;
 }
 0x4c5e88 => {
  { let v: u8 = cpu.add8(cpu.r8(0x1u32.wrapping_add(cpu.ecx)), (cpu.ebx as u8)); cpu.w8(0x1u32.wrapping_add(cpu.ecx), v); }
  pc = 0x4c5e8b; continue;
 }
 0x4c5e8b => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c5e92(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c5e92); }
 let mut pc: u32 = 0x4c5e92;
 loop { match pc {
 0x4c5e92 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x28u32); cpu.esp = v; }
  { let v: u32 = 0xffffffd8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.rf64(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x4c5eb0); f_004cbe02(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)), 0x2du32); }
  { let v: u8 = (cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c5ecf); f_004cbd8b(cpu);
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c5ede); f_004c5ee7(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c5ee7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c5ee7); }
 let mut pc: u32 = 0x4c5ee7;
 loop { match pc {
 0x4c5ee7 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x14u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if cpu.zf { pc = 0x4c5f17; continue; }
  pc = 0x4c5efd; continue;
 }
 0x4c5efd => {
  { cpu.sub32(cpu.eax, cpu.r32(0xcu32.wrapping_add(cpu.ebp))); }
  if !cpu.zf { pc = 0x4c5f17; continue; }
  pc = 0x4c5f02; continue;
 }
 0x4c5f02 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), 0x2du32); }
  { let v: u8 = (cpu.zf) as u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.ebx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u8 = 0x30u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)) & 0x0u8; cpu.w8(0x1u32.wrapping_add(cpu.eax), v); }
  pc = 0x4c5f17; continue;
 }
 0x4c5f17 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), 0x2du32); }
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  if !cpu.zf { pc = 0x4c5f24; continue; }
  pc = 0x4c5f1e; continue;
 }
 0x4c5f1e => {
  { let v: u8 = 0x2du8; cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.edi = v; }
  pc = 0x4c5f24; continue;
 }
 0x4c5f24 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4c5f3b; continue; }
  pc = 0x4c5f2b; continue;
 }
 0x4c5f2b => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4c5f33); f_004c6072(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u8 = 0x30u8; cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x4c5f3d; continue;
 }
 0x4c5f3b => {
  { let v: u32 = cpu.edi.wrapping_add(cpu.eax); cpu.edi = v; }
  pc = 0x4c5f3d; continue;
 }
 0x4c5f3d => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4c5f87; continue; }
  pc = 0x4c5f43; continue;
 }
 0x4c5f43 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4c5f4b); f_004c6072(cpu);
  { let v: u8 = cpu.r8(0x4fed50u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.sf == cpu.of) { pc = 0x4c5f87; continue; }
  pc = 0x4c5f5c; continue;
 }
 0x4c5f5c => {
  { cpu.sub8(cpu.r8(0x14u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if cpu.zf { pc = 0x4c5f66; continue; }
  pc = 0x4c5f62; continue;
 }
 0x4c5f62 => {
  { let v: u32 = cpu.neg32(cpu.esi); cpu.esi = v; }
  pc = 0x4c5f6d; continue;
 }
 0x4c5f66 => {
  { let v: u32 = cpu.neg32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), cpu.esi); }
  if (cpu.sf != cpu.of) { pc = 0x4c5f70; continue; }
  pc = 0x4c5f6d; continue;
 }
 0x4c5f6d => {
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c5f70; continue;
 }
 0x4c5f70 => {
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4c5f79); f_004c6072(cpu);
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x30u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4c5f84); f_004cb8e0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  pc = 0x4c5f87; continue;
 }
 0x4c5f87 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c5f8e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c5f8e); }
 let mut pc: u32 = 0x4c5f8e;
 loop { match pc {
 0x4c5f8e => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x28u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0xffffffd8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.rf64(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x4c5fae); f_004cbe02(cpu);
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)), 0x2du32); }
  { let v: u8 = (cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4c5fd0); f_004cbd8b(cpu);
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub32(cpu.eax, 0xfffffffcu32); }
  if (cpu.sf != cpu.of) { pc = 0x4c6007; continue; }
  pc = 0x4c5fe1; continue;
 }
 0x4c5fe1 => {
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if (cpu.sf == cpu.of) { pc = 0x4c6007; continue; }
  pc = 0x4c5fe5; continue;
 }
 0x4c5fe5 => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x4c5ff3; continue; }
  pc = 0x4c5fe9; continue;
 }
 0x4c5fe9 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if !cpu.zf { pc = 0x4c5fe9; continue; }
  pc = 0x4c5ff0; continue;
 }
 0x4c5ff0 => {
  { let v: u8 = cpu.r8(0xfffffffeu32.wrapping_add(cpu.edi)) & (cpu.eax as u8); cpu.w8(0xfffffffeu32.wrapping_add(cpu.edi), v); }
  pc = 0x4c5ff3; continue;
 }
 0x4c5ff3 => {
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c6002); f_004c5ee7(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  pc = 0x4c601c; continue;
 }
 0x4c6007 => {
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c6019); f_004c5dd0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  pc = 0x4c601c; continue;
 }
 0x4c601c => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c6021(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c6021); }
 let mut pc: u32 = 0x4c6021;
 loop { match pc {
 0x4c6021 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), 0x65u32); }
  if cpu.zf { pc = 0x4c605c; continue; }
  pc = 0x4c602a; continue;
 }
 0x4c602a => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), 0x45u32); }
  if cpu.zf { pc = 0x4c605c; continue; }
  pc = 0x4c6030; continue;
 }
 0x4c6030 => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), 0x66u32); }
  if !cpu.zf { pc = 0x4c6049; continue; }
  pc = 0x4c6036; continue;
 }
 0x4c6036 => {
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c6044); f_004c5e92(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c6049 => {
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c605a); f_004c5f8e(cpu);
  pc = 0x4c606d; continue;
 }
 0x4c605c => {
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c606d); f_004c5d6f(cpu);
  pc = 0x4c606d; continue;
 }
 0x4c606d => {
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c6072(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c6072); }
 let mut pc: u32 = 0x4c6072;
 loop { match pc {
 0x4c6072 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x4c6095; continue; }
  pc = 0x4c607b; continue;
 }
 0x4c607b => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c6086); f_004c7e00(cpu);
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.esi.wrapping_add(cpu.edi); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c6091); f_004c2c00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x4c6095; continue;
 }
 0x4c6095 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c6097(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c6097); }
 let mut pc: u32 = 0x4c6097;
 loop { match pc {
 0x4c6097 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { cpu.and8((cpu.eax as u8), 0x82u8); }
  if cpu.zf { pc = 0x4c61a3; continue; }
  pc = 0x4c60ad; continue;
 }
 0x4c60ad => {
  { cpu.and8((cpu.eax as u8), 0x40u8); }
  if !cpu.zf { pc = 0x4c61a3; continue; }
  pc = 0x4c60b5; continue;
 }
 0x4c60b5 => {
  { cpu.and8((cpu.eax as u8), 0x1u8); }
  if cpu.zf { pc = 0x4c60cf; continue; }
  pc = 0x4c60b9; continue;
 }
 0x4c60b9 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)) & 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { cpu.and8((cpu.eax as u8), 0x10u8); }
  if cpu.zf { pc = 0x4c61a3; continue; }
  pc = 0x4c60c5; continue;
 }
 0x4c60c5 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8) & 0xfeu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x4c60cf; continue;
 }
 0x4c60cf => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)) & 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.eax as u8) & 0xefu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8) | 0x2u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and16((cpu.eax as u16), 0x10cu16); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  if !cpu.zf { pc = 0x4c6109; continue; }
  pc = 0x4c60e7; continue;
 }
 0x4c60e7 => {
  { cpu.sub32(cpu.esi, 0x4fee90u32); }
  if cpu.zf { pc = 0x4c60f7; continue; }
  pc = 0x4c60ef; continue;
 }
 0x4c60ef => {
  { cpu.sub32(cpu.esi, 0x4feeb0u32); }
  if !cpu.zf { pc = 0x4c6102; continue; }
  pc = 0x4c60f7; continue;
 }
 0x4c60f7 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4c60fd); f_004cbf61(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4c6109; continue; }
  pc = 0x4c6102; continue;
 }
 0x4c6102 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c6108); f_004cbf1d(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c6109; continue;
 }
 0x4c6109 => {
  { cpu.and16(cpu.r16(0xcu32.wrapping_add(cpu.esi)), 0x108u16); }
  { let v = cpu.edi; cpu.push(v); }
  if cpu.zf { pc = 0x4c6179; continue; }
  pc = 0x4c6112; continue;
 }
 0x4c6112 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4c6139; continue; }
  pc = 0x4c6129; continue;
 }
 0x4c6129 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4c6131); f_004c9dd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c616f; continue;
 }
 0x4c6139 => {
  { cpu.sub32(cpu.ebx, 0xffffffffu32); }
  if cpu.zf { pc = 0x4c6157; continue; }
  pc = 0x4c613e; continue;
 }
 0x4c613e => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0xd3e7a0u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  pc = 0x4c615c; continue;
 }
 0x4c6157 => {
  { let v: u32 = 0x4ff1a8u32; cpu.eax = v; }
  pc = 0x4c615c; continue;
 }
 0x4c615c => {
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.eax)), 0x20u8); }
  if cpu.zf { pc = 0x4c616f; continue; }
  pc = 0x4c6162; continue;
 }
 0x4c6162 => {
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4c616c); f_004c8fc1(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x4c616f; continue;
 }
 0x4c616f => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4c618d; continue;
 }
 0x4c6179 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4c6187); f_004c9dd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c618d; continue;
 }
 0x4c618d => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), cpu.edi); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  if cpu.zf { pc = 0x4c6199; continue; }
  pc = 0x4c6193; continue;
 }
 0x4c6193 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)) | 0x20u32; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x4c61a8; continue;
 }
 0x4c6199 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0xffu32); cpu.eax = v; }
  pc = 0x4c61ab; continue;
 }
 0x4c61a3 => {
  { let v: u8 = (cpu.eax as u8) | 0x20u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x4c61a8; continue;
 }
 0x4c61a8 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x4c61ab; continue;
 }
 0x4c61ab => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c61af(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c61af); }
 let mut pc: u32 = 0x4c61af;
 loop { match pc {
 0x4c61af => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x248u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.and8((cpu.ebx as u8), (cpu.ebx as u8)); }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x4c68c8; continue; }
  pc = 0x4c61d4; continue;
 }
 0x4c61d4 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  pc = 0x4c61e3; continue;
 }
 0x4c61db => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xffffffd0u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  pc = 0x4c61e3; continue;
 }
 0x4c61e3 => {
  { cpu.sub32(cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)), cpu.edx); }
  if (cpu.sf != cpu.of) { pc = 0x4c68c8; continue; }
  pc = 0x4c61ec; continue;
 }
 0x4c61ec => {
  { cpu.sub8((cpu.ebx as u8), 0x20u8); }
  if (cpu.sf != cpu.of) { pc = 0x4c6204; continue; }
  pc = 0x4c61f1; continue;
 }
 0x4c61f1 => {
  { cpu.sub8((cpu.ebx as u8), 0x78u8); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4c6204; continue; }
  pc = 0x4c61f6; continue;
 }
 0x4c61f6 => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x4d69b8u32.wrapping_add(cpu.eax)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0xfu32; cpu.eax = v; }
  pc = 0x4c6206; continue;
 }
 0x4c6204 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x4c6206; continue;
 }
 0x4c6206 => {
  { let v: u32 = cpu.r8(0x4d69d8u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(8))) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 4u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x7u32); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd0u32.wrapping_add(cpu.ebp), v); }
  if (!cpu.cf && !cpu.zf) { pc = 0x4c68b7; continue; }
  pc = 0x4c621d; continue;
 }
 0x4c621d => {
  pc = cpu.r32(0x4c68d0u32.wrapping_add(cpu.eax.wrapping_mul(4))); continue;
 }
 0x4c6224 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffccu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c68b7; continue;
 }
 0x4c623f => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, 0x20u32); cpu.eax = v; }
  if cpu.zf { pc = 0x4c6282; continue; }
  pc = 0x4c6247; continue;
 }
 0x4c6247 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x3u32); cpu.eax = v; }
  if cpu.zf { pc = 0x4c6279; continue; }
  pc = 0x4c624c; continue;
 }
 0x4c624c => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x8u32); cpu.eax = v; }
  if cpu.zf { pc = 0x4c6270; continue; }
  pc = 0x4c6251; continue;
 }
 0x4c6251 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x4c6267; continue; }
  pc = 0x4c6255; continue;
 }
 0x4c6255 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x3u32); cpu.eax = v; }
  if !cpu.zf { pc = 0x4c68b7; continue; }
  pc = 0x4c625e; continue;
 }
 0x4c625e => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0x8u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c68b7; continue;
 }
 0x4c6267 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0x4u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c68b7; continue;
 }
 0x4c6270 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c68b7; continue;
 }
 0x4c6279 => {
  { let v: u8 = cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0x80u8; cpu.w8(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c68b7; continue;
 }
 0x4c6282 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0x2u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c68b7; continue;
 }
 0x4c628b => {
  { cpu.sub8((cpu.ebx as u8), 0x2au8); }
  if !cpu.zf { pc = 0x4c62b3; continue; }
  pc = 0x4c6290; continue;
 }
 0x4c6290 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c6299); f_004c698e(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  if (cpu.sf == cpu.of) { pc = 0x4c68b7; continue; }
  pc = 0x4c62a5; continue;
 }
 0x4c62a5 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0x4u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  pc = 0x4c62ab; continue;
 }
 0x4c62ab => {
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c68b7; continue;
 }
 0x4c62b3 => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  pc = 0x4c62ab; continue;
 }
 0x4c62c2 => {
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c68b7; continue;
 }
 0x4c62ca => {
  { cpu.sub8((cpu.ebx as u8), 0x2au8); }
  if !cpu.zf { pc = 0x4c62ed; continue; }
  pc = 0x4c62cf; continue;
 }
 0x4c62cf => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c62d8); f_004c698e(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  if (cpu.sf == cpu.of) { pc = 0x4c68b7; continue; }
  pc = 0x4c62e4; continue;
 }
 0x4c62e4 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c68b7; continue;
 }
 0x4c62ed => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c68b7; continue;
 }
 0x4c62ff => {
  { cpu.sub8((cpu.ebx as u8), 0x49u8); }
  if cpu.zf { pc = 0x4c6332; continue; }
  pc = 0x4c6304; continue;
 }
 0x4c6304 => {
  { cpu.sub8((cpu.ebx as u8), 0x68u8); }
  if cpu.zf { pc = 0x4c6329; continue; }
  pc = 0x4c6309; continue;
 }
 0x4c6309 => {
  { cpu.sub8((cpu.ebx as u8), 0x6cu8); }
  if cpu.zf { pc = 0x4c6320; continue; }
  pc = 0x4c630e; continue;
 }
 0x4c630e => {
  { cpu.sub8((cpu.ebx as u8), 0x77u8); }
  if !cpu.zf { pc = 0x4c68b7; continue; }
  pc = 0x4c6317; continue;
 }
 0x4c6317 => {
  { let v: u8 = cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)) | 0x8u8; cpu.w8(0xfffffffdu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c68b7; continue;
 }
 0x4c6320 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0x10u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c68b7; continue;
 }
 0x4c6329 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0x20u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c68b7; continue;
 }
 0x4c6332 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), 0x36u8); }
  if !cpu.zf { pc = 0x4c634b; continue; }
  pc = 0x4c6337; continue;
 }
 0x4c6337 => {
  { cpu.sub8(cpu.r8(0x1u32.wrapping_add(cpu.edi)), 0x34u8); }
  if !cpu.zf { pc = 0x4c634b; continue; }
  pc = 0x4c633d; continue;
 }
 0x4c633d => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u8 = cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)) | 0x80u8; cpu.w8(0xfffffffdu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c68b7; continue;
 }
 0x4c634b => {
  { let v: u32 = cpu.edx; cpu.w32(0xffffffd0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c634e; continue;
 }
 0x4c634e => {
  { let v: u32 = cpu.r32(0x4feb40u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { cpu.and8(cpu.r8(0x1u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))), 0x80u8); }
  if cpu.zf { pc = 0x4c637a; continue; }
  pc = 0x4c6361; continue;
 }
 0x4c6361 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c6371); f_004c68f0(cpu);
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c637a; continue;
 }
 0x4c637a => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c638a); f_004c68f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x4c68b7; continue;
 }
 0x4c6392 => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x67u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4c65ba; continue; }
  pc = 0x4c639e; continue;
 }
 0x4c639e => {
  { cpu.sub32(cpu.eax, 0x65u32); }
  if (cpu.sf == cpu.of) { pc = 0x4c643d; continue; }
  pc = 0x4c63a7; continue;
 }
 0x4c63a7 => {
  { cpu.sub32(cpu.eax, 0x58u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4c649b; continue; }
  pc = 0x4c63b0; continue;
 }
 0x4c63b0 => {
  if cpu.zf { pc = 0x4c662e; continue; }
  pc = 0x4c63b6; continue;
 }
 0x4c63b6 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x43u32); cpu.eax = v; }
  if cpu.zf { pc = 0x4c645e; continue; }
  pc = 0x4c63bf; continue;
 }
 0x4c63bf => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x4c6433; continue; }
  pc = 0x4c63c3; continue;
 }
 0x4c63c3 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x4c6433; continue; }
  pc = 0x4c63c7; continue;
 }
 0x4c63c7 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0xcu32); cpu.eax = v; }
  if !cpu.zf { pc = 0x4c67b9; continue; }
  pc = 0x4c63d0; continue;
 }
 0x4c63d0 => {
  { cpu.and16(cpu.r16(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x830u16); }
  if !cpu.zf { pc = 0x4c63dc; continue; }
  pc = 0x4c63d8; continue;
 }
 0x4c63d8 => {
  { let v: u8 = cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)) | 0x8u8; cpu.w8(0xfffffffdu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c63dc; continue;
 }
 0x4c63dc => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0xffffffffu32); }
  if !cpu.zf { pc = 0x4c63e9; continue; }
  pc = 0x4c63e4; continue;
 }
 0x4c63e4 => {
  { let v: u32 = 0x7fffffffu32; cpu.esi = v; }
  pc = 0x4c63e9; continue;
 }
 0x4c63e9 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c63f2); f_004c698e(cpu);
  { cpu.and16(cpu.r16(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x810u16); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x4c6602; continue; }
  pc = 0x4c6404; continue;
 }
 0x4c6404 => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x4c6411; continue; }
  pc = 0x4c6408; continue;
 }
 0x4c6408 => {
  { let v: u32 = cpu.r32(0x4fea0cu32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c6411; continue;
 }
 0x4c6411 => {
  { let v: u32 = 0x1u32; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  pc = 0x4c641a; continue;
 }
 0x4c641a => {
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x4c65f9; continue; }
  pc = 0x4c6425; continue;
 }
 0x4c6425 => {
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.eax)), 0x0u16); }
  if cpu.zf { pc = 0x4c65f9; continue; }
  pc = 0x4c642f; continue;
 }
 0x4c642f => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x4c641a; continue;
 }
 0x4c6433 => {
  { let v: u32 = 0x1u32; cpu.w32(0xffffffccu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8).wrapping_add(0x20u8); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  pc = 0x4c643d; continue;
 }
 0x4c643d => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0x40u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xfffffdb8u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, cpu.edx); }
  { let v: u32 = cpu.edi; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  if (cpu.sf == cpu.of) { pc = 0x4c6521; continue; }
  pc = 0x4c6452; continue;
 }
 0x4c6452 => {
  { let v: u32 = 0x6u32; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c652f; continue;
 }
 0x4c645e => {
  { cpu.and16(cpu.r16(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x830u16); }
  if !cpu.zf { pc = 0x4c646a; continue; }
  pc = 0x4c6466; continue;
 }
 0x4c6466 => {
  { let v: u8 = cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)) | 0x8u8; cpu.w8(0xfffffffdu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c646a; continue;
 }
 0x4c646a => {
  { cpu.and16(cpu.r16(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x810u16); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  if cpu.zf { pc = 0x4c64b1; continue; }
  pc = 0x4c6476; continue;
 }
 0x4c6476 => {
  cpu.push(0x4c647b); f_004c69ab(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffdb8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c6488); f_004cbf8a(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x4c64c4; continue; }
  pc = 0x4c6492; continue;
 }
 0x4c6492 => {
  { let v: u32 = 0x1u32; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c64c4; continue;
 }
 0x4c649b => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x5au32); cpu.eax = v; }
  if cpu.zf { pc = 0x4c64d2; continue; }
  pc = 0x4c64a0; continue;
 }
 0x4c64a0 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x9u32); cpu.eax = v; }
  if cpu.zf { pc = 0x4c646a; continue; }
  pc = 0x4c64a5; continue;
 }
 0x4c64a5 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x4c6694; continue; }
  pc = 0x4c64ac; continue;
 }
 0x4c64ac => {
  pc = 0x4c67b9; continue;
 }
 0x4c64b1 => {
  cpu.push(0x4c64b6); f_004c698e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xfffffdb8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x1u32; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c64c4; continue;
 }
 0x4c64c4 => {
  { let v: u32 = 0xfffffdb8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c67b9; continue;
 }
 0x4c64d2 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c64db); f_004c698e(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x4c6513; continue; }
  pc = 0x4c64e0; continue;
 }
 0x4c64e0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x4c6513; continue; }
  pc = 0x4c64e7; continue;
 }
 0x4c64e7 => {
  { cpu.and8(cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)), 0x8u8); }
  if cpu.zf { pc = 0x4c6504; continue; }
  pc = 0x4c64ed; continue;
 }
 0x4c64ed => {
  { let v: u32 = cpu.r16(0x0u32.wrapping_add(cpu.eax)) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.shr32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x1u32; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c67b9; continue;
 }
 0x4c6504 => {
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r16(0x0u32.wrapping_add(cpu.eax)) as i16 as i32 as u32; cpu.eax = v; }
  pc = 0x4c67b6; continue;
 }
 0x4c6513 => {
  { let v: u32 = cpu.r32(0x4fea08u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x4c65af; continue;
 }
 0x4c6521 => {
  if !cpu.zf { pc = 0x4c652f; continue; }
  pc = 0x4c6523; continue;
 }
 0x4c6523 => {
  { cpu.sub8((cpu.ebx as u8), 0x67u8); }
  if !cpu.zf { pc = 0x4c652f; continue; }
  pc = 0x4c6528; continue;
 }
 0x4c6528 => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c652f; continue;
 }
 0x4c652f => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_add(0x8u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffb8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffbcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffdb8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffb8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4fe9f0u32); cpu.push(0x4c655f); cpu.call(t);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.and32(cpu.esi, 0x80u32); cpu.esi = v; }
  if cpu.zf { pc = 0x4c6581; continue; }
  pc = 0x4c656d; continue;
 }
 0x4c656d => {
  { cpu.sub32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x4c6581; continue; }
  pc = 0x4c6573; continue;
 }
 0x4c6573 => {
  { let v: u32 = 0xfffffdb8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4fe9fcu32); cpu.push(0x4c6580); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c6581; continue;
 }
 0x4c6581 => {
  { cpu.sub8((cpu.ebx as u8), 0x67u8); }
  if !cpu.zf { pc = 0x4c6598; continue; }
  pc = 0x4c6586; continue;
 }
 0x4c6586 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x4c6598; continue; }
  pc = 0x4c658a; continue;
 }
 0x4c658a => {
  { let v: u32 = 0xfffffdb8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4fe9f4u32); cpu.push(0x4c6597); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c6598; continue;
 }
 0x4c6598 => {
  { cpu.sub8(cpu.r8(0xfffffdb8u32.wrapping_add(cpu.ebp)), 0x2du8); }
  if !cpu.zf { pc = 0x4c65ae; continue; }
  pc = 0x4c65a1; continue;
 }
 0x4c65a1 => {
  { let v: u8 = cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)) | 0x1u8; cpu.w8(0xfffffffdu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xfffffdb9u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c65ae; continue;
 }
 0x4c65ae => {
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x4c65af; continue;
 }
 0x4c65af => {
  cpu.push(0x4c65b4); f_004c7e00(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c67b6; continue;
 }
 0x4c65ba => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x69u32); cpu.eax = v; }
  if cpu.zf { pc = 0x4c6694; continue; }
  pc = 0x4c65c3; continue;
 }
 0x4c65c3 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x5u32); cpu.eax = v; }
  if cpu.zf { pc = 0x4c666a; continue; }
  pc = 0x4c65cc; continue;
 }
 0x4c65cc => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x4c6657; continue; }
  pc = 0x4c65d3; continue;
 }
 0x4c65d3 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x4c6627; continue; }
  pc = 0x4c65d6; continue;
 }
 0x4c65d6 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x3u32); cpu.eax = v; }
  if cpu.zf { pc = 0x4c63dc; continue; }
  pc = 0x4c65df; continue;
 }
 0x4c65df => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x4c6698; continue; }
  pc = 0x4c65e7; continue;
 }
 0x4c65e7 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x3u32); cpu.eax = v; }
  if !cpu.zf { pc = 0x4c67b9; continue; }
  pc = 0x4c65f0; continue;
 }
 0x4c65f0 => {
  { let v: u32 = 0x27u32; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c6635; continue;
 }
 0x4c65f9 => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 1u32); cpu.eax = v; }
  pc = 0x4c67b6; continue;
 }
 0x4c6602 => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x4c660f; continue; }
  pc = 0x4c6606; continue;
 }
 0x4c6606 => {
  { let v: u32 = cpu.r32(0x4fea08u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c660f; continue;
 }
 0x4c660f => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  pc = 0x4c6611; continue;
 }
 0x4c6611 => {
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x4c6620; continue; }
  pc = 0x4c6618; continue;
 }
 0x4c6618 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); }
  if cpu.zf { pc = 0x4c6620; continue; }
  pc = 0x4c661d; continue;
 }
 0x4c661d => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x4c6611; continue;
 }
 0x4c6620 => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ecx); cpu.eax = v; }
  pc = 0x4c67b6; continue;
 }
 0x4c6627 => {
  { let v: u32 = 0x8u32; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c662e; continue;
 }
 0x4c662e => {
  { let v: u32 = 0x7u32; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c6635; continue;
 }
 0x4c6635 => {
  { cpu.and8(cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x80u8); }
  { let v: u32 = 0x10u32; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x4c669f; continue; }
  pc = 0x4c6642; continue;
 }
 0x4c6642 => {
  { let v: u8 = cpu.r8(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = 0x30u8; cpu.w8(0xffffffeau32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x51u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = 0x2u32; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xffffffebu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c669f; continue;
 }
 0x4c6657 => {
  { cpu.and8(cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x80u8); }
  { let v: u32 = 0x8u32; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x4c669f; continue; }
  pc = 0x4c6664; continue;
 }
 0x4c6664 => {
  { let v: u8 = cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)) | 0x2u8; cpu.w8(0xfffffffdu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c669f; continue;
 }
 0x4c666a => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c6673); f_004c698e(cpu);
  { cpu.and8(cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x20u8); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x4c6683; continue; }
  pc = 0x4c667a; continue;
 }
 0x4c667a => {
  { let v: u16 = cpu.r16(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4c6688; continue;
 }
 0x4c6683 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4c6688; continue;
 }
 0x4c6688 => {
  { let v: u32 = 0x1u32; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c68b7; continue;
 }
 0x4c6694 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0x40u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c6698; continue;
 }
 0x4c6698 => {
  { let v: u32 = 0xau32; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c669f; continue;
 }
 0x4c669f => {
  { cpu.and8(cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)), 0x80u8); }
  if cpu.zf { pc = 0x4c66b1; continue; }
  pc = 0x4c66a5; continue;
 }
 0x4c66a5 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c66ae); f_004c699b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c66f2; continue;
 }
 0x4c66b1 => {
  { cpu.and8(cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x20u8); }
  if cpu.zf { pc = 0x4c66d8; continue; }
  pc = 0x4c66b7; continue;
 }
 0x4c66b7 => {
  { cpu.and8(cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x40u8); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  if cpu.zf { pc = 0x4c66cd; continue; }
  pc = 0x4c66c1; continue;
 }
 0x4c66c1 => {
  cpu.push(0x4c66c6); f_004c698e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.eax = v; }
  pc = 0x4c66ca; continue;
 }
 0x4c66ca => {
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  pc = 0x4c66f2; continue;
 }
 0x4c66cd => {
  cpu.push(0x4c66d2); f_004c698e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  pc = 0x4c66ca; continue;
 }
 0x4c66d8 => {
  { cpu.and8(cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x40u8); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  if cpu.zf { pc = 0x4c66ea; continue; }
  pc = 0x4c66e2; continue;
 }
 0x4c66e2 => {
  cpu.push(0x4c66e7); f_004c698e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c66ca; continue;
 }
 0x4c66ea => {
  cpu.push(0x4c66ef); f_004c698e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  pc = 0x4c66f2; continue;
 }
 0x4c66f2 => {
  { cpu.and8(cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x40u8); }
  if cpu.zf { pc = 0x4c6713; continue; }
  pc = 0x4c66f8; continue;
 }
 0x4c66f8 => {
  { cpu.and32(cpu.edx, cpu.edx); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4c6713; continue; }
  pc = 0x4c66fc; continue;
 }
 0x4c66fc => {
  if (cpu.sf != cpu.of) { pc = 0x4c6702; continue; }
  pc = 0x4c66fe; continue;
 }
 0x4c66fe => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.cf { pc = 0x4c6713; continue; }
  pc = 0x4c6702; continue;
 }
 0x4c6702 => {
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.adc32(cpu.edx, 0x0u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.neg32(cpu.edx); cpu.edx = v; }
  { let v: u8 = cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)) | 0x1u8; cpu.w8(0xfffffffdu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  pc = 0x4c6717; continue;
 }
 0x4c6713 => {
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  pc = 0x4c6717; continue;
 }
 0x4c6717 => {
  { cpu.and8(cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)), 0x80u8); }
  if !cpu.zf { pc = 0x4c6720; continue; }
  pc = 0x4c671d; continue;
 }
 0x4c671d => {
  { let v: u32 = cpu.edi & 0x0u32; cpu.edi = v; }
  pc = 0x4c6720; continue;
 }
 0x4c6720 => {
  { cpu.sub32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if (cpu.sf == cpu.of) { pc = 0x4c672f; continue; }
  pc = 0x4c6726; continue;
 }
 0x4c6726 => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c6733; continue;
 }
 0x4c672f => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0xfffffff7u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c6733; continue;
 }
 0x4c6733 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.edi); cpu.eax = v; }
  if !cpu.zf { pc = 0x4c673d; continue; }
  pc = 0x4c6739; continue;
 }
 0x4c6739 => {
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c673d; continue;
 }
 0x4c673d => {
  { let v: u32 = 0xffffffb7u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c6743; continue;
 }
 0x4c6743 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4c6753; continue; }
  pc = 0x4c674d; continue;
 }
 0x4c674d => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.edi); cpu.eax = v; }
  if cpu.zf { pc = 0x4c678e; continue; }
  pc = 0x4c6753; continue;
 }
 0x4c6753 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffc0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffc4u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x4c6766); f_004cc0c0(cpu);
  { let v = cpu.r32(0xffffffc4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x30u32); cpu.ebx = v; }
  { let v = cpu.r32(0xffffffc0u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c6778); f_004cc050(cpu);
  { cpu.sub32(cpu.ebx, 0x39u32); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4c6784; continue; }
  pc = 0x4c6781; continue;
 }
 0x4c6781 => {
  { let v: u32 = cpu.ebx.wrapping_add(cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp))); cpu.ebx = v; }
  pc = 0x4c6784; continue;
 }
 0x4c6784 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4c6743; continue;
 }
 0x4c678e => {
  { let v: u32 = 0xffffffb7u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { cpu.and8(cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)), 0x2u8); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x4c67b9; continue; }
  pc = 0x4c67a0; continue;
 }
 0x4c67a0 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), 0x30u8); }
  if !cpu.zf { pc = 0x4c67ac; continue; }
  pc = 0x4c67a8; continue;
 }
 0x4c67a8 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4c67b9; continue; }
  pc = 0x4c67ac; continue;
 }
 0x4c67ac => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u8 = 0x30u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x4c67b6; continue;
 }
 0x4c67b6 => {
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c67b9; continue;
 }
 0x4c67b9 => {
  { cpu.sub32(cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x4c68b7; continue; }
  pc = 0x4c67c3; continue;
 }
 0x4c67c3 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.and8((cpu.ebx as u8), 0x40u8); }
  if cpu.zf { pc = 0x4c67f1; continue; }
  pc = 0x4c67cb; continue;
 }
 0x4c67cb => {
  { cpu.and8(((cpu.ebx >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x4c67d6; continue; }
  pc = 0x4c67d0; continue;
 }
 0x4c67d0 => {
  { let v: u8 = 0x2du8; cpu.w8(0xffffffeau32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c67ea; continue;
 }
 0x4c67d6 => {
  { cpu.and8((cpu.ebx as u8), 0x1u8); }
  if cpu.zf { pc = 0x4c67e1; continue; }
  pc = 0x4c67db; continue;
 }
 0x4c67db => {
  { let v: u8 = 0x2bu8; cpu.w8(0xffffffeau32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c67ea; continue;
 }
 0x4c67e1 => {
  { cpu.and8((cpu.ebx as u8), 0x2u8); }
  if cpu.zf { pc = 0x4c67f1; continue; }
  pc = 0x4c67e6; continue;
 }
 0x4c67e6 => {
  { let v: u8 = 0x20u8; cpu.w8(0xffffffeau32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c67ea; continue;
 }
 0x4c67ea => {
  { let v: u32 = 0x1u32; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c67f1; continue;
 }
 0x4c67f1 => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp))); cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.esi = v; }
  { cpu.and8((cpu.ebx as u8), 0xcu8); }
  if !cpu.zf { pc = 0x4c6811; continue; }
  pc = 0x4c67ff; continue;
 }
 0x4c67ff => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x20u32; cpu.push(v); }
  cpu.push(0x4c680e); f_004c6925(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x4c6811; continue;
 }
 0x4c6811 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffeau32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c6824); f_004c6956(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.and8((cpu.ebx as u8), 0x8u8); }
  if cpu.zf { pc = 0x4c6843; continue; }
  pc = 0x4c682c; continue;
 }
 0x4c682c => {
  { cpu.and8((cpu.ebx as u8), 0x4u8); }
  if !cpu.zf { pc = 0x4c6843; continue; }
  pc = 0x4c6831; continue;
 }
 0x4c6831 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x30u32; cpu.push(v); }
  cpu.push(0x4c6840); f_004c6925(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x4c6843; continue;
 }
 0x4c6843 => {
  { cpu.sub32(cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x4c688a; continue; }
  pc = 0x4c6849; continue;
 }
 0x4c6849 => {
  { cpu.sub32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4c688a; continue; }
  pc = 0x4c684f; continue;
 }
 0x4c684f => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.eax); cpu.edi = v; }
  pc = 0x4c6858; continue;
 }
 0x4c6858 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  cpu.push(0x4c6867); f_004cbf8a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4c689f; continue; }
  pc = 0x4c686d; continue;
 }
 0x4c686d => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c687e); f_004c6956(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4c6858; continue; }
  pc = 0x4c6888; continue;
 }
 0x4c6888 => {
  pc = 0x4c689f; continue;
 }
 0x4c688a => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c689c); f_004c6956(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x4c689f; continue;
 }
 0x4c689f => {
  { cpu.and8(cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x4u8); }
  if cpu.zf { pc = 0x4c68b7; continue; }
  pc = 0x4c68a5; continue;
 }
 0x4c68a5 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x20u32; cpu.push(v); }
  cpu.push(0x4c68b4); f_004c6925(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x4c68b7; continue;
 }
 0x4c68b7 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.and8((cpu.ebx as u8), (cpu.ebx as u8)); }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x4c61db; continue; }
  pc = 0x4c68c8; continue;
 }
 0x4c68c8 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c68f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c68f0); }
 let mut pc: u32 = 0x4c68f0;
 loop { match pc {
 0x4c68f0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0x4u32.wrapping_add(cpu.ecx))); cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  if cpu.sf { pc = 0x4c6909; continue; }
  pc = 0x4c68fb; continue;
 }
 0x4c68fb => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = (cpu.eax as u8) as u32; cpu.eax = v; }
  pc = 0x4c6914; continue;
 }
 0x4c6909 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c6912); f_004c6097(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c6914; continue;
 }
 0x4c6914 => {
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  if !cpu.zf { pc = 0x4c6921; continue; }
  pc = 0x4c691c; continue;
 }
 0x4c691c => {
  { let v: u32 = cpu.or32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0xffffffffu32); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c6921 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.eax))); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c6925(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c6925); }
 let mut pc: u32 = 0x4c6925;
 loop { match pc {
 0x4c6925 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4c6953; continue; }
  pc = 0x4c6932; continue;
 }
 0x4c6932 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  pc = 0x4c6936; continue;
 }
 0x4c6936 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x4c6944); f_004c68f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), 0xffffffffu32); }
  if cpu.zf { pc = 0x4c6953; continue; }
  pc = 0x4c694c; continue;
 }
 0x4c694c => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4c6936; continue; }
  pc = 0x4c6953; continue;
 }
 0x4c6953 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c6956(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c6956); }
 let mut pc: u32 = 0x4c6956;
 loop { match pc {
 0x4c6956 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4c698a; continue; }
  pc = 0x4c6964; continue;
 }
 0x4c6964 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  pc = 0x4c696c; continue;
 }
 0x4c696c => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) as i8 as i32 as u32; cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c697b); f_004c68f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), 0xffffffffu32); }
  if cpu.zf { pc = 0x4c698a; continue; }
  pc = 0x4c6983; continue;
 }
 0x4c6983 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4c696c; continue; }
  pc = 0x4c698a; continue;
 }
 0x4c698a => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c698e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c698e); }
 let mut pc: u32 = 0x4c698e;
 loop { match pc {
 0x4c698e => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x4u32); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c699b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c699b); }
 let mut pc: u32 = 0x4c699b;
 loop { match pc {
 0x4c699b => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x8u32); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c69ab(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c69ab); }
 let mut pc: u32 = 0x4c69ab;
 loop { match pc {
 0x4c69ab => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x4u32); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u16 = cpu.r16(0xfffffffcu32.wrapping_add(cpu.eax)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c69c4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c69c4); }
 let mut pc: u32 = 0x4c69c4;
 loop { match pc {
 0x4c69c4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.r32(0x4u32.wrapping_add(cpu.eax)), 0x6u32); }
  if !cpu.zf { pc = 0x4c6a64; continue; }
  pc = 0x4c69e2; continue;
 }
 0x4c69e2 => {
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  pc = 0x4c69f7; continue;
 }
 0x4c69f7 => {
  { cpu.sub32(cpu.esi, 0xffffffffu32); }
  if cpu.zf { pc = 0x4c6a5d; continue; }
  pc = 0x4c69fc; continue;
 }
 0x4c69fc => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(2)); cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4))), 0x0u32); }
  if cpu.zf { pc = 0x4c6a4b; continue; }
  pc = 0x4c6a06; continue;
 }
 0x4c6a06 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebx); cpu.ebp = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.push(0x4c6a0f); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x4c6a4b; continue; }
  pc = 0x4c6a18; continue;
 }
 0x4c6a18 => {
  if cpu.sf { pc = 0x4c6a56; continue; }
  pc = 0x4c6a1a; continue;
 }
 0x4c6a1a => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4c6a23); f_004c1f18(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebx); cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4c6a30); f_004c1f5a(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(2)); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  cpu.push(0x4c6a41); f_004c1fee(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  let t = cpu.r32(0x8u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.push(0x4c6a4b); cpu.call(t);
  pc = 0x4c6a4b; continue;
 }
 0x4c6a4b => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.esi = v; }
  pc = 0x4c69f7; continue;
 }
 0x4c6a56 => {
  { let v: u32 = 0x0u32; cpu.eax = v; }
  pc = 0x4c6a79; continue;
 }
 0x4c6a5d => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x4c6a79; continue;
 }
 0x4c6a64 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebx); cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4c6a70); f_004c1f5a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x4c6a79; continue;
 }
 0x4c6a79 => {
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
pub fn f_004c6a9c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c6a9c); }
 let mut pc: u32 = 0x4c6a9c;
 loop { match pc {
 0x4c6a9c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { cpu.sub32(cpu.r32(0x4ff480u32), 0x0u32); }
  if !cpu.zf { pc = 0x4c6ad1; continue; }
  pc = 0x4c6aa8; continue;
 }
 0x4c6aa8 => {
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.rf64(0xcu32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { cpu.fpush(0.0); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf64(0xcu32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x4c6acc); f_004c7052(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x24u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c6ad1 => {
  cpu.push(0x4c6ad6); f_004c3da3(cpu);
  { let v = 0xffffu32; cpu.push(v); }
  { let v: u32 = 0x21u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c6ae9); f_004c72c7(cpu);
  { let v = cpu.rf64(0xcu32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c6af0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c6af0); }
 let mut pc: u32 = 0x4c6af0;
 loop { match pc {
 0x4c6af0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x58u32); cpu.esp = v; }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c6b05); f_004c6e3b(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4c6b2e; continue; }
  pc = 0x4c6b0c; continue;
 }
 0x4c6b0c => {
  { let v: u32 = 0x18u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)) & 0xfffffffeu32; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x20u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffa8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c6b2b); f_004c6b88(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  pc = 0x4c6b2e; continue;
 }
 0x4c6b2e => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c6b36); f_004c7127(cpu);
  { cpu.sub32(cpu.r32(0x4ff480u32), 0x0u32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4c6b6c; continue; }
  pc = 0x4c6b40; continue;
 }
 0x4c6b40 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c6b6c; continue; }
  pc = 0x4c6b44; continue;
 }
 0x4c6b44 => {
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.rf64(0x18u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { cpu.fpush(0.0); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf64(0x10u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c6b67); f_004c7052(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x24u32); cpu.esp = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c6b6c => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c6b72); f_004c70da(cpu);
  { let v: u32 = 0xffffu32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c6b81); f_004c72c7(cpu);
  { let v = cpu.rf64(0x18u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c6b88(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c6b88); }
 let mut pc: u32 = 0x4c6b88;
 loop { match pc {
 0x4c6b88 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = cpu.r8(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), 0x10u8); }
  if cpu.zf { pc = 0x4c6bba; continue; }
  pc = 0x4c6bad; continue;
 }
 0x4c6bad => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0xc000008fu32; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)) | cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x4c6bba; continue;
 }
 0x4c6bba => {
  { cpu.and8((cpu.ecx as u8), 0x2u8); }
  if cpu.zf { pc = 0x4c6bcd; continue; }
  pc = 0x4c6bbf; continue;
 }
 0x4c6bbf => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0xc0000093u32; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)) | 0x2u32; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x4c6bcd; continue;
 }
 0x4c6bcd => {
  { cpu.and8((cpu.ebx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x4c6bdf; continue; }
  pc = 0x4c6bd1; continue;
 }
 0x4c6bd1 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0xc0000091u32; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)) | 0x4u32; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x4c6bdf; continue;
 }
 0x4c6bdf => {
  { cpu.and8((cpu.ecx as u8), 0x4u8); }
  if cpu.zf { pc = 0x4c6bf2; continue; }
  pc = 0x4c6be4; continue;
 }
 0x4c6be4 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0xc000008eu32; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)) | 0x8u32; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x4c6bf2; continue;
 }
 0x4c6bf2 => {
  { cpu.and8((cpu.ecx as u8), 0x8u8); }
  if cpu.zf { pc = 0x4c6c05; continue; }
  pc = 0x4c6bf7; continue;
 }
 0x4c6bf7 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0xc0000090u32; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)) | 0x10u32; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x4c6c05; continue;
 }
 0x4c6c05 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.edx & 0xffffffefu32; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 4u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx | cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.ecx & 0x4u32; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 1u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx & 0xfffffff7u32; cpu.edx = v; }
  { let v: u32 = cpu.ecx | cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 1u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x4u32; cpu.ecx = v; }
  { let v: u32 = cpu.edx & 0xfffffffbu32; cpu.edx = v; }
  { let v: u32 = cpu.ecx | cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 3u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.edx & 0xfffffffdu32; cpu.edx = v; }
  { let v: u32 = cpu.ecx | cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.edx & 0xfffffffeu32; cpu.edx = v; }
  { let v: u32 = cpu.ecx | cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x4c6c83); f_004c72aa(cpu);
  { cpu.and8((cpu.ebx as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x4c6c8e; continue; }
  pc = 0x4c6c87; continue;
 }
 0x4c6c87 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)) | 0x10u32; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x4c6c8e; continue;
 }
 0x4c6c8e => {
  { cpu.and8((cpu.eax as u8), 0x4u8); }
  if cpu.zf { pc = 0x4c6c99; continue; }
  pc = 0x4c6c92; continue;
 }
 0x4c6c92 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)) | 0x8u32; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x4c6c99; continue;
 }
 0x4c6c99 => {
  { cpu.and8((cpu.eax as u8), 0x8u8); }
  if cpu.zf { pc = 0x4c6ca4; continue; }
  pc = 0x4c6c9d; continue;
 }
 0x4c6c9d => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)) | 0x4u32; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x4c6ca4; continue;
 }
 0x4c6ca4 => {
  { cpu.and8((cpu.eax as u8), 0x10u8); }
  if cpu.zf { pc = 0x4c6cae; continue; }
  pc = 0x4c6ca8; continue;
 }
 0x4c6ca8 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)) | cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x4c6cae; continue;
 }
 0x4c6cae => {
  { cpu.and8((cpu.eax as u8), 0x20u8); }
  if cpu.zf { pc = 0x4c6cb8; continue; }
  pc = 0x4c6cb2; continue;
 }
 0x4c6cb2 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)) | cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x4c6cb8; continue;
 }
 0x4c6cb8 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0xc00u32; cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.eax, cpu.ecx); cpu.eax = v; }
  if cpu.zf { pc = 0x4c6cf7; continue; }
  pc = 0x4c6cc3; continue;
 }
 0x4c6cc3 => {
  { cpu.sub32(cpu.eax, 0x400u32); }
  if cpu.zf { pc = 0x4c6ce9; continue; }
  pc = 0x4c6cca; continue;
 }
 0x4c6cca => {
  { cpu.sub32(cpu.eax, 0x800u32); }
  if cpu.zf { pc = 0x4c6cdd; continue; }
  pc = 0x4c6cd1; continue;
 }
 0x4c6cd1 => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.zf { pc = 0x4c6cfd; continue; }
  pc = 0x4c6cd5; continue;
 }
 0x4c6cd5 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) | 0x3u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4c6cfd; continue;
 }
 0x4c6cdd => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0xfffffffeu32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx | cpu.edi; cpu.ecx = v; }
  pc = 0x4c6cf3; continue;
 }
 0x4c6ce9 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0xfffffffdu32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx | cpu.ebx; cpu.ecx = v; }
  pc = 0x4c6cf3; continue;
 }
 0x4c6cf3 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4c6cfd; continue;
 }
 0x4c6cf7 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) & 0xfffffffcu32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4c6cfd; continue;
 }
 0x4c6cfd => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x300u32; cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.eax, cpu.ecx); cpu.eax = v; }
  if cpu.zf { pc = 0x4c6d28; continue; }
  pc = 0x4c6d08; continue;
 }
 0x4c6d08 => {
  { cpu.sub32(cpu.eax, 0x200u32); }
  if cpu.zf { pc = 0x4c6d1b; continue; }
  pc = 0x4c6d0f; continue;
 }
 0x4c6d0f => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.zf { pc = 0x4c6d35; continue; }
  pc = 0x4c6d13; continue;
 }
 0x4c6d13 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) & 0xffffffe3u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4c6d35; continue;
 }
 0x4c6d1b => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0xffffffe7u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx | 0x4u32; cpu.ecx = v; }
  pc = 0x4c6d33; continue;
 }
 0x4c6d28 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0xffffffebu32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx | 0x8u32; cpu.ecx = v; }
  pc = 0x4c6d33; continue;
 }
 0x4c6d33 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4c6d35; continue;
 }
 0x4c6d35 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0xfffu32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx & 0xfffe001fu32; cpu.edx = v; }
  { let v: u32 = cpu.ecx | cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)) | cpu.ebx; cpu.w32(0x20u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0xffffffe3u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx | cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.rf64(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf64(0x10u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.eax)) | cpu.ebx; cpu.w32(0x50u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0xffffffe3u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx | cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x50u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.rf64(0x0u32.wrapping_add(cpu.edi)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf64(0x40u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  cpu.push(0x4c6d93); f_004c72b8(cpu);
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4d51c8u32); cpu.push(0x4c6da3); cpu.call(t);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.eax)), 0x10u8); }
  if cpu.zf { pc = 0x4c6daf; continue; }
  pc = 0x4c6dac; continue;
 }
 0x4c6dac => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) & 0xfffffffeu32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x4c6daf; continue;
 }
 0x4c6daf => {
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.eax)), 0x8u8); }
  if cpu.zf { pc = 0x4c6db8; continue; }
  pc = 0x4c6db5; continue;
 }
 0x4c6db5 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) & 0xfffffffbu32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x4c6db8; continue;
 }
 0x4c6db8 => {
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.eax)), 0x4u8); }
  if cpu.zf { pc = 0x4c6dc1; continue; }
  pc = 0x4c6dbe; continue;
 }
 0x4c6dbe => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) & 0xfffffff7u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x4c6dc1; continue;
 }
 0x4c6dc1 => {
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.eax)), 0x2u8); }
  if cpu.zf { pc = 0x4c6dca; continue; }
  pc = 0x4c6dc7; continue;
 }
 0x4c6dc7 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) & 0xffffffefu32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x4c6dca; continue;
 }
 0x4c6dca => {
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.eax)), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x4c6dd2; continue; }
  pc = 0x4c6dcf; continue;
 }
 0x4c6dcf => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) & 0xffffffdfu32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x4c6dd2; continue;
 }
 0x4c6dd2 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = 0xfffff3ffu32; cpu.edx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { let v: u32 = cpu.sub32(cpu.ecx, 0x0u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x4c6e06; continue; }
  pc = 0x4c6de1; continue;
 }
 0x4c6de1 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if cpu.zf { pc = 0x4c6dfa; continue; }
  pc = 0x4c6de4; continue;
 }
 0x4c6de4 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if cpu.zf { pc = 0x4c6df0; continue; }
  pc = 0x4c6de7; continue;
 }
 0x4c6de7 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4c6e08; continue; }
  pc = 0x4c6dea; continue;
 }
 0x4c6dea => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)) | 0xcu8; cpu.w8(0x1u32.wrapping_add(cpu.esi), v); }
  pc = 0x4c6e08; continue;
 }
 0x4c6df0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u8 = ((cpu.ecx >> 8) as u8) & 0xfbu8; cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = ((cpu.ecx >> 8) as u8) | 0x8u8; cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  pc = 0x4c6e02; continue;
 }
 0x4c6dfa => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u8 = ((cpu.ecx >> 8) as u8) & 0xf7u8; cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = ((cpu.ecx >> 8) as u8) | 0x4u8; cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  pc = 0x4c6e02; continue;
 }
 0x4c6e02 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x4c6e08; continue;
 }
 0x4c6e06 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) & cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x4c6e08; continue;
 }
 0x4c6e08 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x7u32; cpu.ecx = v; }
  { let v: u32 = cpu.sub32(cpu.ecx, 0x0u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x4c6e28; continue; }
  pc = 0x4c6e15; continue;
 }
 0x4c6e15 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if cpu.zf { pc = 0x4c6e1f; continue; }
  pc = 0x4c6e18; continue;
 }
 0x4c6e18 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4c6e31; continue; }
  pc = 0x4c6e1b; continue;
 }
 0x4c6e1b => {
  { let v: u32 = cpu.and32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x4c6e31; continue;
 }
 0x4c6e1f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & cpu.edx; cpu.ecx = v; }
  { let v: u8 = cpu.or8(((cpu.ecx >> 8) as u8), 0x2u8); cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  pc = 0x4c6e2f; continue;
 }
 0x4c6e28 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & cpu.edx; cpu.ecx = v; }
  { let v: u8 = cpu.or8(((cpu.ecx >> 8) as u8), 0x3u8); cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  pc = 0x4c6e2f; continue;
 }
 0x4c6e2f => {
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x4c6e31; continue;
 }
 0x4c6e31 => {
  { let v = cpu.rf64(0x40u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c6e3b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c6e3b); }
 let mut pc: u32 = 0x4c6e3b;
 loop { match pc {
 0x4c6e3b => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.edi & 0x1fu32; cpu.edi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.and8((cpu.eax as u8), 0x8u8); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  if cpu.zf { pc = 0x4c6e66; continue; }
  pc = 0x4c6e52; continue;
 }
 0x4c6e52 => {
  { cpu.and8(cpu.r8(0x10u32.wrapping_add(cpu.ebp)), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x4c6e66; continue; }
  pc = 0x4c6e57; continue;
 }
 0x4c6e57 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4c6e5d); f_004c72ea(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.edi & 0xfffffff7u32; cpu.edi = v; }
  pc = 0x4c7030; continue;
 }
 0x4c6e66 => {
  { cpu.and8((cpu.eax as u8), 0x4u8); }
  if cpu.zf { pc = 0x4c6e80; continue; }
  pc = 0x4c6e6a; continue;
 }
 0x4c6e6a => {
  { cpu.and8(cpu.r8(0x10u32.wrapping_add(cpu.ebp)), 0x4u8); }
  if cpu.zf { pc = 0x4c6e80; continue; }
  pc = 0x4c6e70; continue;
 }
 0x4c6e70 => {
  { let v = 0x4u32; cpu.push(v); }
  cpu.push(0x4c6e77); f_004c72ea(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.edi & 0xfffffffbu32; cpu.edi = v; }
  pc = 0x4c7030; continue;
 }
 0x4c6e80 => {
  { cpu.and8((cpu.ebx as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x4c6f5a; continue; }
  pc = 0x4c6e88; continue;
 }
 0x4c6e88 => {
  { cpu.and8(cpu.r8(0x10u32.wrapping_add(cpu.ebp)), 0x8u8); }
  if cpu.zf { pc = 0x4c6f5a; continue; }
  pc = 0x4c6e92; continue;
 }
 0x4c6e92 => {
  { let v = 0x8u32; cpu.push(v); }
  cpu.push(0x4c6e99); f_004c72ea(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = 0xc00u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, cpu.eax); cpu.ecx = v; }
  if cpu.zf { pc = 0x4c6f32; continue; }
  pc = 0x4c6eaa; continue;
 }
 0x4c6eaa => {
  { cpu.sub32(cpu.ecx, 0x400u32); }
  if cpu.zf { pc = 0x4c6f0a; continue; }
  pc = 0x4c6eb2; continue;
 }
 0x4c6eb2 => {
  { cpu.sub32(cpu.ecx, 0x800u32); }
  if cpu.zf { pc = 0x4c6ee2; continue; }
  pc = 0x4c6eba; continue;
 }
 0x4c6eba => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if !cpu.zf { pc = 0x4c6f52; continue; }
  pc = 0x4c6ec2; continue;
 }
 0x4c6ec2 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.rf64(0x0u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x4d5738u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.rf64(0x4feaf8u32); cpu.fpush(v); }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if (!cpu.cf && !cpu.zf) { pc = 0x4c6eda; continue; }
  pc = 0x4c6ed8; continue;
 }
 0x4c6ed8 => {
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  pc = 0x4c6eda; continue;
 }
 0x4c6eda => {
  { let v = cpu.st(0); cpu.wf64(0xfffffff4u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf64(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  pc = 0x4c6f50; continue;
 }
 0x4c6ee2 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.rf64(0x0u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x4d5738u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if (cpu.cf || cpu.zf) { pc = 0x4c6efa; continue; }
  pc = 0x4c6ef2; continue;
 }
 0x4c6ef2 => {
  { let v = cpu.rf64(0x4feae8u32); cpu.fpush(v); }
  pc = 0x4c6f02; continue;
 }
 0x4c6efa => {
  { let v = cpu.rf64(0x4feaf8u32); cpu.fpush(v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  pc = 0x4c6f02; continue;
 }
 0x4c6f02 => {
  { let v = cpu.st(0); cpu.wf64(0xfffffff4u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf64(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  pc = 0x4c6f50; continue;
 }
 0x4c6f0a => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.rf64(0x0u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x4d5738u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if (cpu.cf || cpu.zf) { pc = 0x4c6f22; continue; }
  pc = 0x4c6f1a; continue;
 }
 0x4c6f1a => {
  { let v = cpu.rf64(0x4feaf8u32); cpu.fpush(v); }
  pc = 0x4c6f2a; continue;
 }
 0x4c6f22 => {
  { let v = cpu.rf64(0x4feae8u32); cpu.fpush(v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  pc = 0x4c6f2a; continue;
 }
 0x4c6f2a => {
  { let v = cpu.st(0); cpu.wf64(0xfffffff4u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf64(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  pc = 0x4c6f50; continue;
 }
 0x4c6f32 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.rf64(0x0u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x4d5738u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.rf64(0x4feae8u32); cpu.fpush(v); }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if (!cpu.cf && !cpu.zf) { pc = 0x4c6f4a; continue; }
  pc = 0x4c6f48; continue;
 }
 0x4c6f48 => {
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  pc = 0x4c6f4a; continue;
 }
 0x4c6f4a => {
  { let v = cpu.st(0); cpu.wf64(0xfffffff4u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf64(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  pc = 0x4c6f50; continue;
 }
 0x4c6f50 => {
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.ecx), v); cpu.fpop(); }
  pc = 0x4c6f52; continue;
 }
 0x4c6f52 => {
  { let v: u32 = cpu.edi & 0xfffffffeu32; cpu.edi = v; }
  pc = 0x4c7030; continue;
 }
 0x4c6f5a => {
  { cpu.and8((cpu.eax as u8), 0x2u8); }
  if cpu.zf { pc = 0x4c7030; continue; }
  pc = 0x4c6f62; continue;
 }
 0x4c6f62 => {
  { cpu.and8(cpu.r8(0x10u32.wrapping_add(cpu.ebp)), 0x10u8); }
  if cpu.zf { pc = 0x4c7030; continue; }
  pc = 0x4c6f6c; continue;
 }
 0x4c6f6c => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { cpu.and8((cpu.eax as u8), 0x10u8); }
  if cpu.zf { pc = 0x4c6f75; continue; }
  pc = 0x4c6f73; continue;
 }
 0x4c6f73 => {
  { let v: u32 = cpu.ebx; cpu.esi = v; }
  pc = 0x4c6f75; continue;
 }
 0x4c6f75 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.rf64(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf64(0xfffffff4u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf64(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x4d5738u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if cpu.zf { pc = 0x4c701e; continue; }
  pc = 0x4c6f8f; continue;
 }
 0x4c6f8f => {
  { let v = cpu.rf64(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x4c6fa0); f_004c71e9(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0xfffffff4u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = 0xfffffa00u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0xfffffbceu32); }
  if (cpu.sf == cpu.of) { pc = 0x4c6fc0; continue; }
  pc = 0x4c6fb7; continue;
 }
 0x4c6fb7 => {
  { cpu.fpush(0.0); }
  { let v: u32 = cpu.ebx; cpu.esi = v; }
  { let v = cpu.st(0); cpu.wf64(0xfffffff4u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  pc = 0x4c7014; continue;
 }
 0x4c6fc0 => {
  { let v = cpu.rf64(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x4d5738u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if !cpu.cf { pc = 0x4c6fd2; continue; }
  pc = 0x4c6fce; continue;
 }
 0x4c6fce => {
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  pc = 0x4c6fd4; continue;
 }
 0x4c6fd2 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  pc = 0x4c6fd4; continue;
 }
 0x4c6fd4 => {
  { let v: u8 = cpu.r8(0xfffffffau32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0xfu32; cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) | 0x10u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0xfffffffau32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xfffffc03u32; cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x4c7008; continue; }
  pc = 0x4c6fe9; continue;
 }
 0x4c6fe9 => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ecx); cpu.eax = v; }
  pc = 0x4c6feb; continue;
 }
 0x4c6feb => {
  { cpu.and8(cpu.r8(0xfffffff4u32.wrapping_add(cpu.ebp)), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x4c6ff6; continue; }
  pc = 0x4c6ff0; continue;
 }
 0x4c6ff0 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x4c6ff6; continue; }
  pc = 0x4c6ff4; continue;
 }
 0x4c6ff4 => {
  { let v: u32 = cpu.ebx; cpu.esi = v; }
  pc = 0x4c6ff6; continue;
 }
 0x4c6ff6 => {
  { let v: u32 = cpu.shr32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)), 1u32); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { cpu.and8(cpu.r8(0xfffffff8u32.wrapping_add(cpu.ebp)), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x4c7002; continue; }
  pc = 0x4c6ffe; continue;
 }
 0x4c6ffe => {
  { let v: u8 = cpu.r8(0xfffffff7u32.wrapping_add(cpu.ebp)) | 0x80u8; cpu.w8(0xfffffff7u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c7002; continue;
 }
 0x4c7002 => {
  { let v: u32 = cpu.shr32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), 1u32); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x4c6feb; continue; }
  pc = 0x4c7008; continue;
 }
 0x4c7008 => {
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x4c7014; continue; }
  pc = 0x4c700c; continue;
 }
 0x4c700c => {
  { let v = cpu.rf64(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf64(0xfffffff4u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  pc = 0x4c7014; continue;
 }
 0x4c7014 => {
  { let v = cpu.rf64(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  pc = 0x4c7020; continue;
 }
 0x4c701e => {
  { let v: u32 = cpu.ebx; cpu.esi = v; }
  pc = 0x4c7020; continue;
 }
 0x4c7020 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  if cpu.zf { pc = 0x4c702d; continue; }
  pc = 0x4c7025; continue;
 }
 0x4c7025 => {
  { let v = 0x10u32; cpu.push(v); }
  cpu.push(0x4c702c); f_004c72ea(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c702d; continue;
 }
 0x4c702d => {
  { let v: u32 = cpu.edi & 0xfffffffdu32; cpu.edi = v; }
  pc = 0x4c7030; continue;
 }
 0x4c7030 => {
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.ebp)), 0x10u8); }
  if cpu.zf { pc = 0x4c7047; continue; }
  pc = 0x4c7036; continue;
 }
 0x4c7036 => {
  { cpu.and8(cpu.r8(0x10u32.wrapping_add(cpu.ebp)), 0x20u8); }
  if cpu.zf { pc = 0x4c7047; continue; }
  pc = 0x4c703c; continue;
 }
 0x4c703c => {
  { let v = 0x20u32; cpu.push(v); }
  cpu.push(0x4c7043); f_004c72ea(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.edi & 0xffffffefu32; cpu.edi = v; }
  pc = 0x4c7047; continue;
 }
 0x4c7047 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u8 = (cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c7052(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c7052); }
 let mut pc: u32 = 0x4c7052;
 loop { match pc {
 0x4c7052 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x20u32); cpu.esp = v; }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c7060); f_004c7102(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x4c70bd; continue; }
  pc = 0x4c7068; continue;
 }
 0x4c7068 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = 0xffffu32; cpu.push(v); }
  { let v = cpu.r32(0x28u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x4c70a0); f_004c72c7(cpu);
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c70a9); f_004cc135(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4c70b7; continue; }
  pc = 0x4c70b0; continue;
 }
 0x4c70b0 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c70b6); f_004c70da(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c70b7; continue;
 }
 0x4c70b7 => {
  { let v = cpu.rf64(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c70bd => {
  { let v = 0xffffu32; cpu.push(v); }
  { let v = cpu.r32(0x28u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c70ca); f_004c72c7(cpu);
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c70d2); f_004c70da(cpu);
  { let v = cpu.rf64(0x20u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c70da(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c70da); }
 let mut pc: u32 = 0x4c70da;
 loop { match pc {
 0x4c70da => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.zf { pc = 0x4c70f6; continue; }
  pc = 0x4c70e3; continue;
 }
 0x4c70e3 => {
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4c7101; continue; }
  pc = 0x4c70e5; continue;
 }
 0x4c70e5 => {
  { cpu.sub32(cpu.eax, 0x3u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4c7101; continue; }
  pc = 0x4c70ea; continue;
 }
 0x4c70ea => {
  cpu.push(0x4c70ef); f_004c3da3(cpu);
  { let v: u32 = 0x22u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c70f6 => {
  cpu.push(0x4c70fb); f_004c3da3(cpu);
  { let v: u32 = 0x21u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4c7101; continue;
 }
 0x4c7101 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c7102(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c7102); }
 let mut pc: u32 = 0x4c7102;
 loop { match pc {
 0x4c7102 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = 0x4fea10u32; cpu.eax = v; }
  pc = 0x4c7109; continue;
 }
 0x4c7109 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.r32(0x4u32.wrapping_add(cpu.esp))); }
  if cpu.zf { pc = 0x4c711f; continue; }
  pc = 0x4c7111; continue;
 }
 0x4c7111 => {
  { let v: u32 = cpu.eax.wrapping_add(0x8u32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, 0x4feae8u32); }
  if (cpu.sf != cpu.of) { pc = 0x4c7109; continue; }
  pc = 0x4c711c; continue;
 }
 0x4c711c => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c711f => {
  { let v: u32 = cpu.r32(0x4fea14u32.wrapping_add(cpu.ecx.wrapping_mul(8))); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c7127(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c7127); }
 let mut pc: u32 = 0x4c7127;
 loop { match pc {
 0x4c7127 => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.esp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), 0x20u8); }
  if cpu.zf { pc = 0x4c7133; continue; }
  pc = 0x4c712f; continue;
 }
 0x4c712f => {
  { let v = 0x5u32; cpu.push(v); }
  pc = 0x4c7149; continue;
 }
 0x4c7133 => {
  { cpu.and8((cpu.eax as u8), 0x8u8); }
  if cpu.zf { pc = 0x4c713b; continue; }
  pc = 0x4c7137; continue;
 }
 0x4c7137 => {
  { let v = 0x1u32; cpu.push(v); }
  pc = 0x4c7149; continue;
 }
 0x4c713b => {
  { cpu.and8((cpu.eax as u8), 0x4u8); }
  if cpu.zf { pc = 0x4c7143; continue; }
  pc = 0x4c713f; continue;
 }
 0x4c713f => {
  { let v = 0x2u32; cpu.push(v); }
  pc = 0x4c7149; continue;
 }
 0x4c7143 => {
  { cpu.and8((cpu.eax as u8), 0x1u8); }
  if cpu.zf { pc = 0x4c714b; continue; }
  pc = 0x4c7147; continue;
 }
 0x4c7147 => {
  { let v = 0x3u32; cpu.push(v); }
  pc = 0x4c7149; continue;
 }
 0x4c7149 => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c714b => {
  { let v: u32 = (cpu.eax as u8) as u32; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x2u32; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 1u32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c7154(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c7154); }
 let mut pc: u32 = 0x4c7154;
 loop { match pc {
 0x4c7154 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.round(cpu.st(0)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf64(0xfffffff8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf64(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c7166(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c7166); }
 let mut pc: u32 = 0x4c7166;
 loop { match pc {
 0x4c7166 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xeu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = cpu.eax.wrapping_add(0x3feu32); cpu.eax = v; }
  { let v: u16 = (cpu.ecx as u16) & 0x800fu16; cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v = cpu.st(0); cpu.wf64(0xfffffff8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = cpu.shl32(cpu.eax, 4u32); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.ecx); cpu.eax = v; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0xfffffffeu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.rf64(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c718f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c718f); }
 let mut pc: u32 = 0x4c718f;
 loop { match pc {
 0x4c718f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0x7ff00000u32); }
  if !cpu.zf { pc = 0x4c71a6; continue; }
  pc = 0x4c719d; continue;
 }
 0x4c719d => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), cpu.edx); }
  if !cpu.zf { pc = 0x4c71b8; continue; }
  pc = 0x4c71a2; continue;
 }
 0x4c71a2 => {
  { let v = 0x1u32; cpu.push(v); }
  pc = 0x4c71e2; continue;
 }
 0x4c71a6 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0xfff00000u32); }
  if !cpu.zf { pc = 0x4c71b8; continue; }
  pc = 0x4c71af; continue;
 }
 0x4c71af => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), cpu.edx); }
  if !cpu.zf { pc = 0x4c71b8; continue; }
  pc = 0x4c71b4; continue;
 }
 0x4c71b4 => {
  { let v = 0x2u32; cpu.push(v); }
  pc = 0x4c71e2; continue;
 }
 0x4c71b8 => {
  { let v: u32 = cpu.r32(0xeu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x7ff8u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx & cpu.eax; cpu.ecx = v; }
  { cpu.sub16((cpu.ecx as u16), (cpu.eax as u16)); }
  if !cpu.zf { pc = 0x4c71cb; continue; }
  pc = 0x4c71c7; continue;
 }
 0x4c71c7 => {
  { let v = 0x3u32; cpu.push(v); }
  pc = 0x4c71e2; continue;
 }
 0x4c71cb => {
  { cpu.sub16((cpu.ecx as u16), 0x7ff0u16); }
  if !cpu.zf { pc = 0x4c71e5; continue; }
  pc = 0x4c71d2; continue;
 }
 0x4c71d2 => {
  { cpu.and32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0x7ffffu32); }
  if !cpu.zf { pc = 0x4c71e0; continue; }
  pc = 0x4c71db; continue;
 }
 0x4c71db => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), cpu.edx); }
  if cpu.zf { pc = 0x4c71e5; continue; }
  pc = 0x4c71e0; continue;
 }
 0x4c71e0 => {
  { let v = 0x4u32; cpu.push(v); }
  pc = 0x4c71e2; continue;
 }
 0x4c71e2 => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c71e5 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c71e9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c71e9); }
 let mut pc: u32 = 0x4c71e9;
 loop { match pc {
 0x4c71e9 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x4d5738u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if !cpu.zf { pc = 0x4c7209; continue; }
  pc = 0x4c71fd; continue;
 }
 0x4c71fd => {
  { cpu.fpush(0.0); }
  { let v: u32 = cpu.xor32(cpu.esi, cpu.esi); cpu.esi = v; }
  { let v = cpu.st(0); cpu.wf64(0xfffffff8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  pc = 0x4c729f; continue;
 }
 0x4c7209 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.and16(cpu.r16(0xeu32.wrapping_add(cpu.ebp)), 0x7ff0u16); }
  if !cpu.zf { pc = 0x4c7278; continue; }
  pc = 0x4c7213; continue;
 }
 0x4c7213 => {
  { cpu.and32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0xfffffu32); }
  if !cpu.zf { pc = 0x4c7221; continue; }
  pc = 0x4c721c; continue;
 }
 0x4c721c => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if cpu.zf { pc = 0x4c7278; continue; }
  pc = 0x4c7221; continue;
 }
 0x4c7221 => {
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x4d5738u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = 0xfffffc03u32; cpu.esi = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if !cpu.cf { pc = 0x4c7239; continue; }
  pc = 0x4c7234; continue;
 }
 0x4c7234 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x4c723b; continue;
 }
 0x4c7239 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x4c723b; continue;
 }
 0x4c723b => {
  { cpu.and8(cpu.r8(0xeu32.wrapping_add(cpu.ebp)), 0x10u8); }
  if !cpu.zf { pc = 0x4c7254; continue; }
  pc = 0x4c7241; continue;
 }
 0x4c7241 => {
  { let v: u32 = cpu.shl32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 1u32); cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { cpu.and8(cpu.r8(0xbu32.wrapping_add(cpu.ebp)), 0x80u8); }
  if cpu.zf { pc = 0x4c724e; continue; }
  pc = 0x4c724a; continue;
 }
 0x4c724a => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)) | 0x1u32; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c724e; continue;
 }
 0x4c724e => {
  { let v: u32 = cpu.shl32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 1u32); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  pc = 0x4c723b; continue;
 }
 0x4c7254 => {
  { let v: u16 = cpu.r16(0xeu32.wrapping_add(cpu.ebp)) & 0xffefu16; cpu.w16(0xeu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.zf { pc = 0x4c7262; continue; }
  pc = 0x4c725e; continue;
 }
 0x4c725e => {
  { let v: u8 = cpu.r8(0xfu32.wrapping_add(cpu.ebp)) | 0x80u8; cpu.w8(0xfu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c7262; continue;
 }
 0x4c7262 => {
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x4c7270); f_004c7166(cpu);
  { let v = cpu.st(0); cpu.wf64(0xfffffff8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x4c729f; continue;
 }
 0x4c7278 => {
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x4c7286); f_004c7166(cpu);
  { let v: u32 = cpu.r32(0xeu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0xfffffff8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = cpu.shr32(cpu.eax, 4u32); cpu.eax = v; }
  { let v: u16 = (cpu.eax as u16) & 0x7ffu16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.esi = v; }
  { let v: u32 = cpu.sub32(cpu.esi, 0x3feu32); cpu.esi = v; }
  pc = 0x4c729f; continue;
 }
 0x4c729f => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.rf64(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c72aa(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c72aa); }
 let mut pc: u32 = 0x4c72aa;
 loop { match pc {
 0x4c72aa => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  {  }
  { let v = cpu.fstatus(); cpu.w16(0xfffffffeu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r16(0xfffffffeu32.wrapping_add(cpu.ebp)) as i16 as i32 as u32; cpu.eax = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c72b8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c72b8); }
 let mut pc: u32 = 0x4c72b8;
 loop { match pc {
 0x4c72b8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.fstatus(); cpu.w16(0xfffffffeu32.wrapping_add(cpu.ebp), v); }
  {  }
  { let v: u32 = cpu.r16(0xfffffffeu32.wrapping_add(cpu.ebp)) as i16 as i32 as u32; cpu.eax = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c72c7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c72c7); }
 let mut pc: u32 = 0x4c72c7;
 loop { match pc {
 0x4c72c7 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  {  }
  { let v = cpu.fpu_control; cpu.w16(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax & cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.or32(cpu.ecx, cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { cpu.fpu_control = cpu.r16(0xcu32.wrapping_add(cpu.ebp)); }
  { let v: u32 = cpu.r16(0xfffffffcu32.wrapping_add(cpu.ebp)) as i16 as i32 as u32; cpu.eax = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c72ea(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c72ea); }
 let mut pc: u32 = 0x4c72ea;
 loop { match pc {
 0x4c72ea => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), 0x1u8); }
  if cpu.zf { pc = 0x4c7301; continue; }
  pc = 0x4c72f7; continue;
 }
 0x4c72f7 => {
  { let v = cpu.rf80(0x4feb10u32); cpu.fpush(v); }
  { let v = cpu.fi32(cpu.st(0)); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  {  }
  pc = 0x4c7301; continue;
 }
 0x4c7301 => {
  { cpu.and8((cpu.ecx as u8), 0x8u8); }
  if cpu.zf { pc = 0x4c7316; continue; }
  pc = 0x4c7306; continue;
 }
 0x4c7306 => {
  {  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = cpu.rf80(0x4feb10u32); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf64(0xfffffff8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  {  }
  {  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  pc = 0x4c7316; continue;
 }
 0x4c7316 => {
  { cpu.and8((cpu.ecx as u8), 0x10u8); }
  if cpu.zf { pc = 0x4c7325; continue; }
  pc = 0x4c731b; continue;
 }
 0x4c731b => {
  { let v = cpu.rf80(0x4feb1cu32); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf64(0xfffffff8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  {  }
  pc = 0x4c7325; continue;
 }
 0x4c7325 => {
  { cpu.and8((cpu.ecx as u8), 0x4u8); }
  if cpu.zf { pc = 0x4c7333; continue; }
  pc = 0x4c732a; continue;
 }
 0x4c732a => {
  { cpu.fpush(0.0); }
  { cpu.fpush(1.0); }
  { let v = cpu.st(0) / cpu.st(1); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  {  }
  pc = 0x4c7333; continue;
 }
 0x4c7333 => {
  { cpu.and8((cpu.ecx as u8), 0x20u8); }
  if cpu.zf { pc = 0x4c733e; continue; }
  pc = 0x4c7338; continue;
 }
 0x4c7338 => {
  { cpu.fpush(std::f64::consts::PI); }
  { let v = cpu.st(0); cpu.wf64(0xfffffff8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  {  }
  pc = 0x4c733e; continue;
 }
 0x4c733e => {
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c7340(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c7340); }
 let mut pc: u32 = 0x4c7340;
 loop { match pc {
 0x4c7340 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x1c4u32); cpu.esp = v; }
  { let v: u8 = cpu.r8(0xffffffebu32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0xffffffebu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffccu32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x4c7d46; continue; }
  pc = 0x4c7365; continue;
 }
 0x4c7365 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  pc = 0x4c736f; continue;
 }
 0x4c736a => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x4c736f; continue;
 }
 0x4c736f => {
  { cpu.sub32(cpu.r32(0x4fed4cu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4c7387; continue; }
  pc = 0x4c7378; continue;
 }
 0x4c7378 => {
  { let v: u32 = (cpu.eax as u8) as u32; cpu.eax = v; }
  { let v = 0x8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c7383); f_004c7e7b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c7396; continue;
 }
 0x4c7387 => {
  { let v: u32 = cpu.r32(0x4feb40u32); cpu.ecx = v; }
  { let v: u32 = (cpu.eax as u8) as u32; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x8u32; cpu.eax = v; }
  pc = 0x4c7396; continue;
 }
 0x4c7396 => {
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x4c73d0; continue; }
  pc = 0x4c739a; continue;
 }
 0x4c739a => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c73a8); f_004c7dcd(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c73b0); f_004c7db6(cpu);
  { let v: u32 = cpu.r8(0x1u32.wrapping_add(cpu.esi)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c73bb); f_004c4485(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x4c73be; continue;
 }
 0x4c73be => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c73d0; continue; }
  pc = 0x4c73c2; continue;
 }
 0x4c73c2 => {
  { let v: u32 = cpu.r8(0x1u32.wrapping_add(cpu.esi)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c73cd); f_004c4485(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c73be; continue;
 }
 0x4c73d0 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.esi)), 0x25u8); }
  if !cpu.zf { pc = 0x4c7cb2; continue; }
  pc = 0x4c73d9; continue;
 }
 0x4c73d9 => {
  { let v: u8 = cpu.r8(0xffffffcbu32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0xffffffcbu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0xffffffe8u32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0xffffffe9u32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0xffffffe9u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0xfffffff2u32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0xfffffff2u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0xfffffff1u32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0xfffffff1u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0xffffffeau32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0xffffffeau32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u8 = cpu.r8(0xfffffffbu32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0xfffffffbu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0x1u8; cpu.w8(0xfffffff3u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffd0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c7407; continue;
 }
 0x4c7407 => {
  { let v: u32 = cpu.r8(0x1u32.wrapping_add(cpu.esi)) as u32; cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x4fed4cu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4c7424; continue; }
  pc = 0x4c7415; continue;
 }
 0x4c7415 => {
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c7420); f_004c7e7b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c7433; continue;
 }
 0x4c7424 => {
  { let v: u32 = cpu.r32(0x4feb40u32); cpu.ecx = v; }
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x4u32; cpu.eax = v; }
  pc = 0x4c7433; continue;
 }
 0x4c7433 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c7449; continue; }
  pc = 0x4c7437; continue;
 }
 0x4c7437 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c74ae; continue;
 }
 0x4c7449 => {
  { cpu.sub32(cpu.ebx, 0x4eu32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4c748c; continue; }
  pc = 0x4c744e; continue;
 }
 0x4c744e => {
  if cpu.zf { pc = 0x4c74ae; continue; }
  pc = 0x4c7450; continue;
 }
 0x4c7450 => {
  { cpu.sub32(cpu.ebx, 0x2au32); }
  if cpu.zf { pc = 0x4c7487; continue; }
  pc = 0x4c7455; continue;
 }
 0x4c7455 => {
  { cpu.sub32(cpu.ebx, 0x46u32); }
  if cpu.zf { pc = 0x4c74ae; continue; }
  pc = 0x4c745a; continue;
 }
 0x4c745a => {
  { cpu.sub32(cpu.ebx, 0x49u32); }
  if cpu.zf { pc = 0x4c7469; continue; }
  pc = 0x4c745f; continue;
 }
 0x4c745f => {
  { cpu.sub32(cpu.ebx, 0x4cu32); }
  if !cpu.zf { pc = 0x4c749b; continue; }
  pc = 0x4c7464; continue;
 }
 0x4c7464 => {
  { let v: u8 = cpu.inc8(cpu.r8(0xfffffff3u32.wrapping_add(cpu.ebp))); cpu.w8(0xfffffff3u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c74ae; continue;
 }
 0x4c7469 => {
  { cpu.sub8(cpu.r8(0x1u32.wrapping_add(cpu.esi)), 0x36u8); }
  if !cpu.zf { pc = 0x4c749b; continue; }
  pc = 0x4c746f; continue;
 }
 0x4c746f => {
  { cpu.sub8(cpu.r8(0x2u32.wrapping_add(cpu.esi)), 0x34u8); }
  { let v: u32 = 0x2u32.wrapping_add(cpu.esi); cpu.eax = v; }
  if !cpu.zf { pc = 0x4c749b; continue; }
  pc = 0x4c7478; continue;
 }
 0x4c7478 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffd0u32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffd0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x4c74ae; continue;
 }
 0x4c7487 => {
  { let v: u8 = cpu.inc8(cpu.r8(0xfffffff2u32.wrapping_add(cpu.ebp))); cpu.w8(0xfffffff2u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c74ae; continue;
 }
 0x4c748c => {
  { cpu.sub32(cpu.ebx, 0x68u32); }
  if cpu.zf { pc = 0x4c74a8; continue; }
  pc = 0x4c7491; continue;
 }
 0x4c7491 => {
  { cpu.sub32(cpu.ebx, 0x6cu32); }
  if cpu.zf { pc = 0x4c74a0; continue; }
  pc = 0x4c7496; continue;
 }
 0x4c7496 => {
  { cpu.sub32(cpu.ebx, 0x77u32); }
  if cpu.zf { pc = 0x4c74a3; continue; }
  pc = 0x4c749b; continue;
 }
 0x4c749b => {
  { let v: u8 = cpu.inc8(cpu.r8(0xfffffff1u32.wrapping_add(cpu.ebp))); cpu.w8(0xfffffff1u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c74ae; continue;
 }
 0x4c74a0 => {
  { let v: u8 = cpu.inc8(cpu.r8(0xfffffff3u32.wrapping_add(cpu.ebp))); cpu.w8(0xfffffff3u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c74a3; continue;
 }
 0x4c74a3 => {
  { let v: u8 = cpu.inc8(cpu.r8(0xfffffffbu32.wrapping_add(cpu.ebp))); cpu.w8(0xfffffffbu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c74ae; continue;
 }
 0x4c74a8 => {
  { let v: u8 = cpu.dec8(cpu.r8(0xfffffff3u32.wrapping_add(cpu.ebp))); cpu.w8(0xfffffff3u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.dec8(cpu.r8(0xfffffffbu32.wrapping_add(cpu.ebp))); cpu.w8(0xfffffffbu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c74ae; continue;
 }
 0x4c74ae => {
  { cpu.sub8(cpu.r8(0xfffffff1u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if cpu.zf { pc = 0x4c7407; continue; }
  pc = 0x4c74b8; continue;
 }
 0x4c74b8 => {
  { cpu.sub8(cpu.r8(0xfffffff2u32.wrapping_add(cpu.ebp)), 0x0u8); }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x4c74d3; continue; }
  pc = 0x4c74c1; continue;
 }
 0x4c74c1 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffbcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c74d3; continue;
 }
 0x4c74d3 => {
  { let v: u8 = cpu.r8(0xfffffff1u32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0xfffffff1u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub8(cpu.r8(0xfffffffbu32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x4c74f1; continue; }
  pc = 0x4c74dd; continue;
 }
 0x4c74dd => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0x53u8); }
  if cpu.zf { pc = 0x4c74ed; continue; }
  pc = 0x4c74e3; continue;
 }
 0x4c74e3 => {
  { cpu.sub8((cpu.eax as u8), 0x43u8); }
  if cpu.zf { pc = 0x4c74ed; continue; }
  pc = 0x4c74e7; continue;
 }
 0x4c74e7 => {
  { let v: u8 = cpu.r8(0xfffffffbu32.wrapping_add(cpu.ebp)) | 0xffu8; cpu.w8(0xfffffffbu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c74f1; continue;
 }
 0x4c74ed => {
  { let v: u8 = 0x1u8; cpu.w8(0xfffffffbu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c74f1; continue;
 }
 0x4c74f1 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.ebx)) as u32; cpu.esi = v; }
  { let v: u32 = cpu.esi | 0x20u32; cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x6eu32); }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffc4u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x4c752a; continue; }
  pc = 0x4c7502; continue;
 }
 0x4c7502 => {
  { cpu.sub32(cpu.esi, 0x63u32); }
  if cpu.zf { pc = 0x4c751b; continue; }
  pc = 0x4c7507; continue;
 }
 0x4c7507 => {
  { cpu.sub32(cpu.esi, 0x7bu32); }
  if cpu.zf { pc = 0x4c751b; continue; }
  pc = 0x4c750c; continue;
 }
 0x4c750c => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c7518); f_004c7dcd(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c7526; continue;
 }
 0x4c751b => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x4c7526); f_004c7d9c(cpu);
  pc = 0x4c7526; continue;
 }
 0x4c7526 => {
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c752a; continue;
 }
 0x4c752a => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub32(cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)), cpu.eax); }
  if cpu.zf { pc = 0x4c753a; continue; }
  pc = 0x4c7531; continue;
 }
 0x4c7531 => {
  { cpu.sub32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)), cpu.eax); }
  if cpu.zf { pc = 0x4c7d16; continue; }
  pc = 0x4c753a; continue;
 }
 0x4c753a => {
  { cpu.sub32(cpu.esi, 0x6fu32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4c77a1; continue; }
  pc = 0x4c7543; continue;
 }
 0x4c7543 => {
  if cpu.zf { pc = 0x4c7a53; continue; }
  pc = 0x4c7549; continue;
 }
 0x4c7549 => {
  { cpu.sub32(cpu.esi, 0x63u32); }
  if cpu.zf { pc = 0x4c777e; continue; }
  pc = 0x4c7552; continue;
 }
 0x4c7552 => {
  { cpu.sub32(cpu.esi, 0x64u32); }
  if cpu.zf { pc = 0x4c7a53; continue; }
  pc = 0x4c755b; continue;
 }
 0x4c755b => {
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4c77cb; continue; }
  pc = 0x4c7561; continue;
 }
 0x4c7561 => {
  { cpu.sub32(cpu.esi, 0x67u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4c759e; continue; }
  pc = 0x4c7566; continue;
 }
 0x4c7566 => {
  { cpu.sub32(cpu.esi, 0x69u32); }
  if cpu.zf { pc = 0x4c7586; continue; }
  pc = 0x4c756b; continue;
 }
 0x4c756b => {
  { cpu.sub32(cpu.esi, 0x6eu32); }
  if !cpu.zf { pc = 0x4c77cb; continue; }
  pc = 0x4c7574; continue;
 }
 0x4c7574 => {
  { cpu.sub8(cpu.r8(0xfffffff2u32.wrapping_add(cpu.ebp)), 0x0u8); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  if cpu.zf { pc = 0x4c7c81; continue; }
  pc = 0x4c7581; continue;
 }
 0x4c7581 => {
  pc = 0x4c7ca7; continue;
 }
 0x4c7586 => {
  { let v = 0x64u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x4c7589; continue;
 }
 0x4c7589 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0x2du32); }
  if !cpu.zf { pc = 0x4c7813; continue; }
  pc = 0x4c7595; continue;
 }
 0x4c7595 => {
  { let v: u8 = 0x1u8; cpu.w8(0xffffffe9u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c7818; continue;
 }
 0x4c759e => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = 0xfffffe3cu32.wrapping_add(cpu.ebp); cpu.esi = v; }
  { cpu.sub32(cpu.ebx, 0x2du32); }
  if !cpu.zf { pc = 0x4c75ba; continue; }
  pc = 0x4c75ac; continue;
 }
 0x4c75ac => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0xfffffe3cu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xfffffe3du32.wrapping_add(cpu.ebp); cpu.esi = v; }
  pc = 0x4c75bf; continue;
 }
 0x4c75ba => {
  { cpu.sub32(cpu.ebx, 0x2bu32); }
  if !cpu.zf { pc = 0x4c75d6; continue; }
  pc = 0x4c75bf; continue;
 }
 0x4c75bf => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4c75ce); f_004c7d9c(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c75d9; continue;
 }
 0x4c75d6 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  pc = 0x4c75d9; continue;
 }
 0x4c75d9 => {
  { cpu.sub32(cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x4c75e8; continue; }
  pc = 0x4c75df; continue;
 }
 0x4c75df => {
  { cpu.sub32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)), 0x15du32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4c75ef; continue; }
  pc = 0x4c75e8; continue;
 }
 0x4c75e8 => {
  { let v: u32 = 0x15du32; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c75ef; continue;
 }
 0x4c75ef => {
  { cpu.sub32(cpu.r32(0x4fed4cu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4c7604; continue; }
  pc = 0x4c75f8; continue;
 }
 0x4c75f8 => {
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4c7600); f_004c7e7b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c760f; continue;
 }
 0x4c7604 => {
  { let v: u32 = cpu.r32(0x4feb40u32); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x4u32; cpu.eax = v; }
  pc = 0x4c760f; continue;
 }
 0x4c760f => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c7634; continue; }
  pc = 0x4c7613; continue;
 }
 0x4c7613 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c7634; continue; }
  pc = 0x4c761d; continue;
 }
 0x4c761d => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4c762c); f_004c7d9c(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c75ef; continue;
 }
 0x4c7634 => {
  { cpu.sub8(cpu.r8(0x4fed50u32), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x4c76a2; continue; }
  pc = 0x4c763c; continue;
 }
 0x4c763c => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c76a2; continue; }
  pc = 0x4c7646; continue;
 }
 0x4c7646 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4c764f); f_004c7d9c(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u8 = cpu.r8(0x4fed50u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x4c765d; continue;
 }
 0x4c765d => {
  { cpu.sub32(cpu.r32(0x4fed4cu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4c7672; continue; }
  pc = 0x4c7666; continue;
 }
 0x4c7666 => {
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4c766e); f_004c7e7b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c767d; continue;
 }
 0x4c7672 => {
  { let v: u32 = cpu.r32(0x4feb40u32); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x4u32; cpu.eax = v; }
  pc = 0x4c767d; continue;
 }
 0x4c767d => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c76a2; continue; }
  pc = 0x4c7681; continue;
 }
 0x4c7681 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c76a2; continue; }
  pc = 0x4c768b; continue;
 }
 0x4c768b => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4c769a); f_004c7d9c(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c765d; continue;
 }
 0x4c76a2 => {
  { cpu.sub32(cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x4c773a; continue; }
  pc = 0x4c76ac; continue;
 }
 0x4c76ac => {
  { cpu.sub32(cpu.ebx, 0x65u32); }
  if cpu.zf { pc = 0x4c76ba; continue; }
  pc = 0x4c76b1; continue;
 }
 0x4c76b1 => {
  { cpu.sub32(cpu.ebx, 0x45u32); }
  if !cpu.zf { pc = 0x4c773a; continue; }
  pc = 0x4c76ba; continue;
 }
 0x4c76ba => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c773a; continue; }
  pc = 0x4c76c4; continue;
 }
 0x4c76c4 => {
  { let v: u8 = 0x65u8; cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4c76d1); f_004c7d9c(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub32(cpu.ebx, 0x2du32); }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x4c76e1; continue; }
  pc = 0x4c76dc; continue;
 }
 0x4c76dc => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x4c76e6; continue;
 }
 0x4c76e1 => {
  { cpu.sub32(cpu.ebx, 0x2bu32); }
  if !cpu.zf { pc = 0x4c7704; continue; }
  pc = 0x4c76e6; continue;
 }
 0x4c76e6 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4c76f5; continue; }
  pc = 0x4c76f0; continue;
 }
 0x4c76f0 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)) & cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c7704; continue;
 }
 0x4c76f5 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4c76fe); f_004c7d9c(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c7704; continue;
 }
 0x4c7704 => {
  { cpu.sub32(cpu.r32(0x4fed4cu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4c7719; continue; }
  pc = 0x4c770d; continue;
 }
 0x4c770d => {
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4c7715); f_004c7e7b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c7724; continue;
 }
 0x4c7719 => {
  { let v: u32 = cpu.r32(0x4feb40u32); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x4u32; cpu.eax = v; }
  pc = 0x4c7724; continue;
 }
 0x4c7724 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c773a; continue; }
  pc = 0x4c7728; continue;
 }
 0x4c7728 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c773a; continue; }
  pc = 0x4c7732; continue;
 }
 0x4c7732 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x4c76f5; continue;
 }
 0x4c773a => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4c7744); f_004c7db6(cpu);
  { cpu.sub32(cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x4c7d46; continue; }
  pc = 0x4c7750; continue;
 }
 0x4c7750 => {
  { cpu.sub8(cpu.r8(0xfffffff2u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x4c7ca7; continue; }
  pc = 0x4c775a; continue;
 }
 0x4c775a => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffccu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) & 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0xfffffe3cu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r8(0xfffffff3u32.wrapping_add(cpu.ebp)) as i8 as i32 as u32; cpu.eax = v; }
  { let v = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4fe9f8u32); cpu.push(0x4c7776); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x4c7ca7; continue;
 }
 0x4c777e => {
  { cpu.sub32(cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)), cpu.eax); }
  if !cpu.zf { pc = 0x4c778d; continue; }
  pc = 0x4c7783; continue;
 }
 0x4c7783 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x1u32; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c778d; continue;
 }
 0x4c778d => {
  { cpu.sub8(cpu.r8(0xfffffffbu32.wrapping_add(cpu.ebp)), 0x0u8); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4c7797; continue; }
  pc = 0x4c7793; continue;
 }
 0x4c7793 => {
  { let v: u8 = 0x1u8; cpu.w8(0xffffffeau32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c7797; continue;
 }
 0x4c7797 => {
  { let v: u32 = 0x4feb30u32; cpu.edi = v; }
  pc = 0x4c78ac; continue;
 }
 0x4c77a1 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, 0x70u32); cpu.eax = v; }
  if cpu.zf { pc = 0x4c7a4f; continue; }
  pc = 0x4c77ac; continue;
 }
 0x4c77ac => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x3u32); cpu.eax = v; }
  if cpu.zf { pc = 0x4c789d; continue; }
  pc = 0x4c77b5; continue;
 }
 0x4c77b5 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x4c7a53; continue; }
  pc = 0x4c77bd; continue;
 }
 0x4c77bd => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x3u32); cpu.eax = v; }
  if cpu.zf { pc = 0x4c7589; continue; }
  pc = 0x4c77c6; continue;
 }
 0x4c77c6 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x3u32); cpu.eax = v; }
  if cpu.zf { pc = 0x4c77ef; continue; }
  pc = 0x4c77cb; continue;
 }
 0x4c77cb => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.ebx)) as u32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp))); }
  if !cpu.zf { pc = 0x4c7d16; continue; }
  pc = 0x4c77d7; continue;
 }
 0x4c77d7 => {
  { let v: u8 = cpu.dec8(cpu.r8(0xffffffebu32.wrapping_add(cpu.ebp))); cpu.w8(0xffffffebu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub8(cpu.r8(0xfffffff2u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x4c7ca7; continue; }
  pc = 0x4c77e4; continue;
 }
 0x4c77e4 => {
  { let v: u32 = cpu.r32(0xffffffbcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c7ca7; continue;
 }
 0x4c77ef => {
  { cpu.sub8(cpu.r8(0xfffffffbu32.wrapping_add(cpu.ebp)), 0x0u8); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4c77f9; continue; }
  pc = 0x4c77f5; continue;
 }
 0x4c77f5 => {
  { let v: u8 = 0x1u8; cpu.w8(0xffffffeau32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c77f9; continue;
 }
 0x4c77f9 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), 0x5eu8); }
  if !cpu.zf { pc = 0x4c78b0; continue; }
  pc = 0x4c7809; continue;
 }
 0x4c7809 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.eax); cpu.edi = v; }
  pc = 0x4c78ac; continue;
 }
 0x4c7813 => {
  { cpu.sub32(cpu.ebx, 0x2bu32); }
  if !cpu.zf { pc = 0x4c783a; continue; }
  pc = 0x4c7818; continue;
 }
 0x4c7818 => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x4c7829; continue; }
  pc = 0x4c781d; continue;
 }
 0x4c781d => {
  { cpu.sub32(cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x4c7829; continue; }
  pc = 0x4c7823; continue;
 }
 0x4c7823 => {
  { let v: u8 = 0x1u8; cpu.w8(0xfffffff1u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c783a; continue;
 }
 0x4c7829 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x4c7834); f_004c7d9c(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c783a; continue;
 }
 0x4c783a => {
  { cpu.sub32(cpu.ebx, 0x30u32); }
  if !cpu.zf { pc = 0x4c7a88; continue; }
  pc = 0x4c7843; continue;
 }
 0x4c7843 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x4c784e); f_004c7d9c(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub8((cpu.ebx as u8), 0x78u8); }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x4c7888; continue; }
  pc = 0x4c7859; continue;
 }
 0x4c7859 => {
  { cpu.sub8((cpu.ebx as u8), 0x58u8); }
  if cpu.zf { pc = 0x4c7888; continue; }
  pc = 0x4c785e; continue;
 }
 0x4c785e => {
  { cpu.sub32(cpu.esi, 0x78u32); }
  { let v: u32 = 0x1u32; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x4c7872; continue; }
  pc = 0x4c786a; continue;
 }
 0x4c786a => {
  { let v = 0x6fu32; cpu.push(v); }
  pc = 0x4c786c; continue;
 }
 0x4c786c => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x4c7a88; continue;
 }
 0x4c7872 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4c787e); f_004c7db6(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = 0x30u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x4c7a85; continue;
 }
 0x4c7888 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x4c7893); f_004c7d9c(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v = 0x78u32; cpu.push(v); }
  pc = 0x4c786c; continue;
 }
 0x4c789d => {
  { cpu.sub8(cpu.r8(0xfffffffbu32.wrapping_add(cpu.ebp)), 0x0u8); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4c78a7; continue; }
  pc = 0x4c78a3; continue;
 }
 0x4c78a3 => {
  { let v: u8 = 0x1u8; cpu.w8(0xffffffeau32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c78a7; continue;
 }
 0x4c78a7 => {
  { let v: u32 = 0x4feb28u32; cpu.edi = v; }
  pc = 0x4c78ac; continue;
 }
 0x4c78ac => {
  { let v: u8 = cpu.r8(0xffffffe8u32.wrapping_add(cpu.ebp)) | 0xffu8; cpu.w8(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c78b0; continue;
 }
 0x4c78b0 => {
  { let v = 0x20u32; cpu.push(v); }
  { let v: u32 = 0xffffff9cu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c78bd); f_004cb8e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.r32(0xffffffc4u32.wrapping_add(cpu.ebp)), 0x7bu32); }
  if !cpu.zf { pc = 0x4c78d4; continue; }
  pc = 0x4c78c6; continue;
 }
 0x4c78c6 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), 0x5du8); }
  if !cpu.zf { pc = 0x4c78d4; continue; }
  pc = 0x4c78cb; continue;
 }
 0x4c78cb => {
  { let v: u8 = 0x5du8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u8 = 0x20u8; cpu.w8(0xffffffa7u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c78d7; continue;
 }
 0x4c78d4 => {
  { let v: u8 = cpu.r8(0xffffffcbu32.wrapping_add(cpu.ebp)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  pc = 0x4c78d7; continue;
 }
 0x4c78d7 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0x5du8); }
  if cpu.zf { pc = 0x4c793c; continue; }
  pc = 0x4c78dd; continue;
 }
 0x4c78dd => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub8((cpu.eax as u8), 0x2du8); }
  if !cpu.zf { pc = 0x4c7923; continue; }
  pc = 0x4c78e2; continue;
 }
 0x4c78e2 => {
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x4c7923; continue; }
  pc = 0x4c78e6; continue;
 }
 0x4c78e6 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), 0x5du8); }
  if cpu.zf { pc = 0x4c7923; continue; }
  pc = 0x4c78ed; continue;
 }
 0x4c78ed => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub8((cpu.edx as u8), (cpu.ecx as u8)); }
  if !cpu.cf { pc = 0x4c78f6; continue; }
  pc = 0x4c78f2; continue;
 }
 0x4c78f2 => {
  { let v: u8 = (cpu.ecx as u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x4c78fa; continue;
 }
 0x4c78f6 => {
  { let v: u8 = (cpu.edx as u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  pc = 0x4c78fa; continue;
 }
 0x4c78fa => {
  { cpu.sub8((cpu.edx as u8), (cpu.eax as u8)); }
  if (!cpu.cf && !cpu.zf) { pc = 0x4c791f; continue; }
  pc = 0x4c78fe; continue;
 }
 0x4c78fe => {
  { let v: u32 = (cpu.edx as u8) as u32; cpu.edx = v; }
  { let v: u32 = (cpu.eax as u8) as u32; cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.edx); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x4c7907; continue;
 }
 0x4c7907 => {
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0x7u32; cpu.ecx = v; }
  { let v: u8 = 0x1u8; cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.shr32(cpu.eax, 3u32); cpu.eax = v; }
  { let v: u8 = cpu.shl8((cpu.ebx as u8), (cpu.ecx & 0xff)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = 0xffffff9cu32.wrapping_add(cpu.ebp).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  if !cpu.zf { pc = 0x4c7907; continue; }
  pc = 0x4c791f; continue;
 }
 0x4c791f => {
  { let v: u8 = (cpu.edx as u8) ^ (cpu.edx as u8); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  pc = 0x4c78d7; continue;
 }
 0x4c7923 => {
  { let v: u32 = (cpu.eax as u8) as u32; cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0x7u32; cpu.ecx = v; }
  { let v: u8 = 0x1u8; cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.shr32(cpu.eax, 3u32); cpu.eax = v; }
  { let v: u8 = cpu.shl8((cpu.ebx as u8), (cpu.ecx & 0xff)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = 0xffffff9cu32.wrapping_add(cpu.ebp).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4c78d7; continue;
 }
 0x4c793c => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), 0x0u8); }
  if cpu.zf { pc = 0x4c7d46; continue; }
  pc = 0x4c7945; continue;
 }
 0x4c7945 => {
  { cpu.sub32(cpu.r32(0xffffffc4u32.wrapping_add(cpu.ebp)), 0x7bu32); }
  if !cpu.zf { pc = 0x4c794e; continue; }
  pc = 0x4c794b; continue;
 }
 0x4c794b => {
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c794e; continue;
 }
 0x4c794e => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffd0u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x4c7963); f_004c7db6(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c7965; continue;
 }
 0x4c7965 => {
  { cpu.sub32(cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x4c7979; continue; }
  pc = 0x4c796b; continue;
 }
 0x4c796b => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c7a15; continue; }
  pc = 0x4c7979; continue;
 }
 0x4c7979 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4c7982); f_004c7d9c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x4c7a09; continue; }
  pc = 0x4c798b; continue;
 }
 0x4c798b => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ecx & 0x7u32; cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  { let v: u32 = cpu.r8(0xffffffe8u32.wrapping_add(cpu.ebp)) as i8 as i32 as u32; cpu.ebx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, (cpu.ecx & 0xff)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 3u32); cpu.ecx = v; }
  { let v: u32 = cpu.r8(0xffffff9cu32.wrapping_add(cpu.ebp).wrapping_add(cpu.ecx.wrapping_mul(1))) as i8 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ebx; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.edx); }
  if cpu.zf { pc = 0x4c7a09; continue; }
  pc = 0x4c79a9; continue;
 }
 0x4c79a9 => {
  { cpu.sub8(cpu.r8(0xfffffff2u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x4c7a01; continue; }
  pc = 0x4c79af; continue;
 }
 0x4c79af => {
  { cpu.sub8(cpu.r8(0xffffffeau32.wrapping_add(cpu.ebp)), 0x0u8); }
  if cpu.zf { pc = 0x4c79f6; continue; }
  pc = 0x4c79b5; continue;
 }
 0x4c79b5 => {
  { let v: u32 = cpu.r32(0x4feb40u32); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xffffffc8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = (cpu.eax as u8) as u32; cpu.eax = v; }
  { cpu.and8(cpu.r8(0x1u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))), 0x80u8); }
  if cpu.zf { pc = 0x4c79d5; continue; }
  pc = 0x4c79c8; continue;
 }
 0x4c79c8 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4c79d1); f_004c7d9c(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xffffffc9u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c79d5; continue;
 }
 0x4c79d5 => {
  { let v = cpu.r32(0x4fed4cu32); cpu.push(v); }
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffc2u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c79e8); f_004cc138(cpu);
  { let v: u16 = cpu.r16(0xffffffc2u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x4c79f9; continue;
 }
 0x4c79f6 => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x4c79f9; continue;
 }
 0x4c79f9 => {
  { let v: u32 = cpu.esi; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c7965; continue;
 }
 0x4c7a01 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffd0u32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffd0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c7965; continue;
 }
 0x4c7a09 => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c7a13); f_004c7db6(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c7a15; continue;
 }
 0x4c7a15 => {
  { cpu.sub32(cpu.r32(0xffffffd0u32.wrapping_add(cpu.ebp)), cpu.esi); }
  if cpu.zf { pc = 0x4c7d46; continue; }
  pc = 0x4c7a1e; continue;
 }
 0x4c7a1e => {
  { cpu.sub8(cpu.r8(0xfffffff2u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x4c7ca7; continue; }
  pc = 0x4c7a28; continue;
 }
 0x4c7a28 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffccu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xffffffc4u32.wrapping_add(cpu.ebp)), 0x63u32); }
  if cpu.zf { pc = 0x4c7ca7; continue; }
  pc = 0x4c7a35; continue;
 }
 0x4c7a35 => {
  { cpu.sub8(cpu.r8(0xffffffeau32.wrapping_add(cpu.ebp)), 0x0u8); }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  if cpu.zf { pc = 0x4c7a47; continue; }
  pc = 0x4c7a3e; continue;
 }
 0x4c7a3e => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.eax)) & 0x0u16; cpu.w16(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4c7ca7; continue;
 }
 0x4c7a47 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) & 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4c7ca7; continue;
 }
 0x4c7a4f => {
  { let v: u8 = 0x1u8; cpu.w8(0xfffffff3u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c7a53; continue;
 }
 0x4c7a53 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0x2du32); }
  if !cpu.zf { pc = 0x4c7a61; continue; }
  pc = 0x4c7a5b; continue;
 }
 0x4c7a5b => {
  { let v: u8 = 0x1u8; cpu.w8(0xffffffe9u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c7a66; continue;
 }
 0x4c7a61 => {
  { cpu.sub32(cpu.ebx, 0x2bu32); }
  if !cpu.zf { pc = 0x4c7a88; continue; }
  pc = 0x4c7a66; continue;
 }
 0x4c7a66 => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x4c7a77; continue; }
  pc = 0x4c7a6b; continue;
 }
 0x4c7a6b => {
  { cpu.sub32(cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x4c7a77; continue; }
  pc = 0x4c7a71; continue;
 }
 0x4c7a71 => {
  { let v: u8 = 0x1u8; cpu.w8(0xfffffff1u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c7a88; continue;
 }
 0x4c7a77 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x4c7a82); f_004c7d9c(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x4c7a85; continue;
 }
 0x4c7a85 => {
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c7a88; continue;
 }
 0x4c7a88 => {
  { cpu.sub32(cpu.r32(0xffffffd0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x4c7ba1; continue; }
  pc = 0x4c7a92; continue;
 }
 0x4c7a92 => {
  { cpu.sub8(cpu.r8(0xfffffff1u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x4c7b7f; continue; }
  pc = 0x4c7a9c; continue;
 }
 0x4c7a9c => {
  { cpu.sub32(cpu.esi, 0x78u32); }
  if !cpu.zf { pc = 0x4c7af0; continue; }
  pc = 0x4c7aa1; continue;
 }
 0x4c7aa1 => {
  { cpu.sub32(cpu.r32(0x4fed4cu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4c7ab9; continue; }
  pc = 0x4c7aaa; continue;
 }
 0x4c7aaa => {
  { let v = 0x80u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4c7ab5); f_004c7e7b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c7ac6; continue;
 }
 0x4c7ab9 => {
  { let v: u32 = cpu.r32(0x4feb40u32); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x80u32; cpu.eax = v; }
  pc = 0x4c7ac6; continue;
 }
 0x4c7ac6 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c7b71; continue; }
  pc = 0x4c7ace; continue;
 }
 0x4c7ace => {
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = 0x4u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.push(0x4c7adc); f_004cc260(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x4c7ae8); f_004c7d65(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c7b43; continue;
 }
 0x4c7af0 => {
  { cpu.sub32(cpu.r32(0x4fed4cu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4c7b05; continue; }
  pc = 0x4c7af9; continue;
 }
 0x4c7af9 => {
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4c7b01); f_004c7e7b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c7b10; continue;
 }
 0x4c7b05 => {
  { let v: u32 = cpu.r32(0x4feb40u32); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x4u32; cpu.eax = v; }
  pc = 0x4c7b10; continue;
 }
 0x4c7b10 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c7b71; continue; }
  pc = 0x4c7b14; continue;
 }
 0x4c7b14 => {
  { cpu.sub32(cpu.esi, 0x6fu32); }
  if !cpu.zf { pc = 0x4c7b2e; continue; }
  pc = 0x4c7b19; continue;
 }
 0x4c7b19 => {
  { cpu.sub32(cpu.ebx, 0x38u32); }
  if (cpu.sf == cpu.of) { pc = 0x4c7b71; continue; }
  pc = 0x4c7b1e; continue;
 }
 0x4c7b1e => {
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = 0x3u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.push(0x4c7b2c); f_004cc260(cpu);
  pc = 0x4c7b3d; continue;
 }
 0x4c7b2e => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xau32; cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c7b3d); f_004c7ef0(cpu);
  pc = 0x4c7b3d; continue;
 }
 0x4c7b3d => {
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c7b43; continue;
 }
 0x4c7b43 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v: u32 = cpu.add32(cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)), cpu.eax); cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.adc32(cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)), cpu.edx); cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x4c7b5b; continue; }
  pc = 0x4c7b56; continue;
 }
 0x4c7b56 => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x4c7b7f; continue; }
  pc = 0x4c7b5b; continue;
 }
 0x4c7b5b => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x4c7b66); f_004c7d9c(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c7a9c; continue;
 }
 0x4c7b71 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4c7b7d); f_004c7db6(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c7b7f; continue;
 }
 0x4c7b7f => {
  { cpu.sub8(cpu.r8(0xffffffe9u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if cpu.zf { pc = 0x4c7c65; continue; }
  pc = 0x4c7b89; continue;
 }
 0x4c7b89 => {
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.adc32(cpu.ecx, 0x0u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c7c65; continue;
 }
 0x4c7ba1 => {
  { cpu.sub8(cpu.r8(0xfffffff1u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x4c7c5d; continue; }
  pc = 0x4c7bab; continue;
 }
 0x4c7bab => {
  { cpu.sub32(cpu.esi, 0x78u32); }
  if cpu.zf { pc = 0x4c7bef; continue; }
  pc = 0x4c7bb0; continue;
 }
 0x4c7bb0 => {
  { cpu.sub32(cpu.esi, 0x70u32); }
  if cpu.zf { pc = 0x4c7bef; continue; }
  pc = 0x4c7bb5; continue;
 }
 0x4c7bb5 => {
  { cpu.sub32(cpu.r32(0x4fed4cu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4c7bca; continue; }
  pc = 0x4c7bbe; continue;
 }
 0x4c7bbe => {
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4c7bc6); f_004c7e7b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c7bd5; continue;
 }
 0x4c7bca => {
  { let v: u32 = cpu.r32(0x4feb40u32); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x4u32; cpu.eax = v; }
  pc = 0x4c7bd5; continue;
 }
 0x4c7bd5 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c7c4f; continue; }
  pc = 0x4c7bd9; continue;
 }
 0x4c7bd9 => {
  { cpu.sub32(cpu.esi, 0x6fu32); }
  if !cpu.zf { pc = 0x4c7be8; continue; }
  pc = 0x4c7bde; continue;
 }
 0x4c7bde => {
  { cpu.sub32(cpu.ebx, 0x38u32); }
  if (cpu.sf == cpu.of) { pc = 0x4c7c4f; continue; }
  pc = 0x4c7be3; continue;
 }
 0x4c7be3 => {
  { let v: u32 = cpu.shl32(cpu.edi, 3u32); cpu.edi = v; }
  pc = 0x4c7c27; continue;
 }
 0x4c7be8 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.shl32(cpu.edi, 1u32); cpu.edi = v; }
  pc = 0x4c7c27; continue;
 }
 0x4c7bef => {
  { cpu.sub32(cpu.r32(0x4fed4cu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4c7c07; continue; }
  pc = 0x4c7bf8; continue;
 }
 0x4c7bf8 => {
  { let v = 0x80u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4c7c03); f_004c7e7b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c7c14; continue;
 }
 0x4c7c07 => {
  { let v: u32 = cpu.r32(0x4feb40u32); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x80u32; cpu.eax = v; }
  pc = 0x4c7c14; continue;
 }
 0x4c7c14 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c7c4f; continue; }
  pc = 0x4c7c18; continue;
 }
 0x4c7c18 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.shl32(cpu.edi, 4u32); cpu.edi = v; }
  cpu.push(0x4c7c21); f_004c7d65(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c7c27; continue;
 }
 0x4c7c27 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ebx.wrapping_mul(1)); cpu.edi = v; }
  if cpu.zf { pc = 0x4c7c39; continue; }
  pc = 0x4c7c34; continue;
 }
 0x4c7c34 => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x4c7c5d; continue; }
  pc = 0x4c7c39; continue;
 }
 0x4c7c39 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x4c7c44); f_004c7d9c(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c7bab; continue;
 }
 0x4c7c4f => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4c7c5b); f_004c7db6(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c7c5d; continue;
 }
 0x4c7c5d => {
  { cpu.sub8(cpu.r8(0xffffffe9u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if cpu.zf { pc = 0x4c7c65; continue; }
  pc = 0x4c7c63; continue;
 }
 0x4c7c63 => {
  { let v: u32 = cpu.neg32(cpu.edi); cpu.edi = v; }
  pc = 0x4c7c65; continue;
 }
 0x4c7c65 => {
  { cpu.sub32(cpu.esi, 0x46u32); }
  if !cpu.zf { pc = 0x4c7c6e; continue; }
  pc = 0x4c7c6a; continue;
 }
 0x4c7c6a => {
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c7c6e; continue;
 }
 0x4c7c6e => {
  { cpu.sub32(cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x4c7d46; continue; }
  pc = 0x4c7c78; continue;
 }
 0x4c7c78 => {
  { cpu.sub8(cpu.r8(0xfffffff2u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x4c7ca7; continue; }
  pc = 0x4c7c7e; continue;
 }
 0x4c7c7e => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffccu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c7c81; continue;
 }
 0x4c7c81 => {
  { cpu.sub32(cpu.r32(0xffffffd0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x4c7c97; continue; }
  pc = 0x4c7c87; continue;
 }
 0x4c7c87 => {
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x4c7ca7; continue;
 }
 0x4c7c97 => {
  { cpu.sub8(cpu.r8(0xfffffff3u32.wrapping_add(cpu.ebp)), 0x0u8); }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  if cpu.zf { pc = 0x4c7ca4; continue; }
  pc = 0x4c7ca0; continue;
 }
 0x4c7ca0 => {
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4c7ca7; continue;
 }
 0x4c7ca4 => {
  { let v: u16 = (cpu.edi as u16); cpu.w16(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4c7ca7; continue;
 }
 0x4c7ca7 => {
  { let v: u8 = cpu.inc8(cpu.r8(0xffffffebu32.wrapping_add(cpu.ebp))); cpu.w8(0xffffffebu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  pc = 0x4c7cf4; continue;
 }
 0x4c7cb2 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4c7cbb); f_004c7d9c(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x4c7d21; continue; }
  pc = 0x4c7ccc; continue;
 }
 0x4c7ccc => {
  { let v: u32 = cpu.r32(0x4feb40u32); cpu.ecx = v; }
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { cpu.and8(cpu.r8(0x1u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))), 0x80u8); }
  if cpu.zf { pc = 0x4c7cf4; continue; }
  pc = 0x4c7cdc; continue;
 }
 0x4c7cdc => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4c7ce5); f_004c7d9c(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) as u32; cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x4c7d2f; continue; }
  pc = 0x4c7cf1; continue;
 }
 0x4c7cf1 => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c7cf4; continue;
 }
 0x4c7cf4 => {
  { cpu.sub32(cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x4c7d0a; continue; }
  pc = 0x4c7cfa; continue;
 }
 0x4c7cfa => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.esi)), 0x25u8); }
  if !cpu.zf { pc = 0x4c7d4c; continue; }
  pc = 0x4c7cff; continue;
 }
 0x4c7cff => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x1u32.wrapping_add(cpu.eax)), 0x6eu8); }
  if !cpu.zf { pc = 0x4c7d4c; continue; }
  pc = 0x4c7d08; continue;
 }
 0x4c7d08 => {
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x4c7d0a; continue;
 }
 0x4c7d0a => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if !cpu.zf { pc = 0x4c736a; continue; }
  pc = 0x4c7d14; continue;
 }
 0x4c7d14 => {
  pc = 0x4c7d46; continue;
 }
 0x4c7d16 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  pc = 0x4c7d26; continue;
 }
 0x4c7d21 => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  pc = 0x4c7d26; continue;
 }
 0x4c7d26 => {
  cpu.push(0x4c7d2b); f_004c7db6(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c7d46; continue;
 }
 0x4c7d2f => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c7d39); f_004c7db6(cpu);
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4c7d43); f_004c7db6(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x4c7d46; continue;
 }
 0x4c7d46 => {
  { cpu.sub32(cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x4c7d5d; continue; }
  pc = 0x4c7d4c; continue;
 }
 0x4c7d4c => {
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4c7d60; continue; }
  pc = 0x4c7d53; continue;
 }
 0x4c7d53 => {
  { cpu.sub8(cpu.r8(0xffffffebu32.wrapping_add(cpu.ebp)), (cpu.eax as u8)); }
  if !cpu.zf { pc = 0x4c7d60; continue; }
  pc = 0x4c7d58; continue;
 }
 0x4c7d58 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x4c7d60; continue;
 }
 0x4c7d5d => {
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x4c7d60; continue;
 }
 0x4c7d60 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c7d65(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c7d65); }
 let mut pc: u32 = 0x4c7d65;
 loop { match pc {
 0x4c7d65 => {
  { cpu.sub32(cpu.r32(0x4fed4cu32), 0x1u32); }
  { let v = cpu.esi; cpu.push(v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4c7d7f; continue; }
  pc = 0x4c7d6f; continue;
 }
 0x4c7d6f => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c7d7b); f_004c7e7b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c7d8e; continue;
 }
 0x4c7d7f => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x4feb40u32); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x4u32; cpu.eax = v; }
  pc = 0x4c7d8e; continue;
 }
 0x4c7d8e => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4c7d98; continue; }
  pc = 0x4c7d92; continue;
 }
 0x4c7d92 => {
  { let v: u32 = cpu.esi & 0xffffffdfu32; cpu.esi = v; }
  { let v: u32 = cpu.sub32(cpu.esi, 0x7u32); cpu.esi = v; }
  pc = 0x4c7d98; continue;
 }
 0x4c7d98 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c7d9c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c7d9c); }
 let mut pc: u32 = 0x4c7d9c;
 loop { match pc {
 0x4c7d9c => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0x4u32.wrapping_add(cpu.edx))); cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  if cpu.sf { pc = 0x4c7dae; continue; }
  pc = 0x4c7da5; continue;
 }
 0x4c7da5 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c7dae => {
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x4c7db4); f_004ca2f5(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c7db6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c7db6); }
 let mut pc: u32 = 0x4c7db6;
 loop { match pc {
 0x4c7db6 => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.esp)), 0xffffffffu32); }
  if cpu.zf { pc = 0x4c7dcc; continue; }
  pc = 0x4c7dbd; continue;
 }
 0x4c7dbd => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x4c7dca); f_004cc27f(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c7dcc; continue;
 }
 0x4c7dcc => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c7dcd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c7dcd); }
 let mut pc: u32 = 0x4c7dcd;
 loop { match pc {
 0x4c7dcd => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x4c7dd3; continue;
 }
 0x4c7dd3 => {
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.esi))); cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x4c7dde); f_004c7d9c(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4c7de6); f_004c4485(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4c7dd3; continue; }
  pc = 0x4c7dec; continue;
 }
 0x4c7dec => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c7e00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c7e00); }
 let mut pc: u32 = 0x4c7e00;
 loop { match pc {
 0x4c7e00 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, 0x3u32); }
  if cpu.zf { pc = 0x4c7e20; continue; }
  pc = 0x4c7e0c; continue;
 }
 0x4c7e0c => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x4c7e53; continue; }
  pc = 0x4c7e13; continue;
 }
 0x4c7e13 => {
  { cpu.and32(cpu.ecx, 0x3u32); }
  if !cpu.zf { pc = 0x4c7e0c; continue; }
  pc = 0x4c7e1b; continue;
 }
 0x4c7e1b => {
  { let v: u32 = cpu.eax.wrapping_add(0x0u32); cpu.eax = v; }
  pc = 0x4c7e20; continue;
 }
 0x4c7e20 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = 0x7efefeffu32; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax ^ cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { cpu.and32(cpu.eax, 0x81010100u32); }
  if cpu.zf { pc = 0x4c7e20; continue; }
  pc = 0x4c7e38; continue;
 }
 0x4c7e38 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x4c7e71; continue; }
  pc = 0x4c7e3f; continue;
 }
 0x4c7e3f => {
  { cpu.and8(((cpu.eax >> 8) as u8), ((cpu.eax >> 8) as u8)); }
  if cpu.zf { pc = 0x4c7e67; continue; }
  pc = 0x4c7e43; continue;
 }
 0x4c7e43 => {
  { cpu.and32(cpu.eax, 0xff0000u32); }
  if cpu.zf { pc = 0x4c7e5d; continue; }
  pc = 0x4c7e4a; continue;
 }
 0x4c7e4a => {
  { cpu.and32(cpu.eax, 0xff000000u32); }
  if cpu.zf { pc = 0x4c7e53; continue; }
  pc = 0x4c7e51; continue;
 }
 0x4c7e51 => {
  pc = 0x4c7e20; continue;
 }
 0x4c7e53 => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.ecx); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c7e5d => {
  { let v: u32 = 0xfffffffeu32.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.ecx); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c7e67 => {
  { let v: u32 = 0xfffffffdu32.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.ecx); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c7e71 => {
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.ecx); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c7e7b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c7e7b); }
 let mut pc: u32 = 0x4c7e7b;
 loop { match pc {
 0x4c7e7b => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x100u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x4c7e99; continue; }
  pc = 0x4c7e8d; continue;
 }
 0x4c7e8d => {
  { let v: u32 = cpu.r32(0x4feb40u32); cpu.ecx = v; }
  { let v: u32 = cpu.r16(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))) as u32; cpu.eax = v; }
  pc = 0x4c7eeb; continue;
 }
 0x4c7e99 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4feb40u32); cpu.esi = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 8u32); cpu.ecx = v; }
  { let v: u32 = (cpu.ecx as u8) as u32; cpu.edx = v; }
  { cpu.and8(cpu.r8(0x1u32.wrapping_add(cpu.esi).wrapping_add(cpu.edx.wrapping_mul(2))), 0x80u8); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  if cpu.zf { pc = 0x4c7ebe; continue; }
  pc = 0x4c7eb0; continue;
 }
 0x4c7eb0 => {
  { let v: u8 = cpu.r8(0xfffffffeu32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0xfffffffeu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xfffffffdu32.wrapping_add(cpu.ebp), v); }
  { let v = 0x2u32; cpu.push(v); }
  pc = 0x4c7ec7; continue;
 }
 0x4c7ebe => {
  { let v: u8 = cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0xfffffffdu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = 0x1u32; cpu.push(v); }
  pc = 0x4c7ec7; continue;
 }
 0x4c7ec7 => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = 0xau32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x4c7ede); f_004cc2ed(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4c7ee7; continue; }
  pc = 0x4c7ee5; continue;
 }
 0x4c7ee5 => {
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c7ee7 => {
  { let v: u32 = cpu.r16(0xau32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  pc = 0x4c7eeb; continue;
 }
 0x4c7eeb => {
  { let v: u32 = cpu.and32(cpu.eax, cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c7ef0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c7ef0); }
 let mut pc: u32 = 0x4c7ef0;
 loop { match pc {
 0x4c7ef0 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.or32(cpu.ecx, cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4c7f09; continue; }
  pc = 0x4c7f00; continue;
 }
 0x4c7f00 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.mul32(v); }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 0x4c7f09 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.mul32(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.mul32(v); }
  { let v: u32 = cpu.ebx.wrapping_add(cpu.eax); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.mul32(v); }
  { let v: u32 = cpu.add32(cpu.edx, cpu.ebx); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c7f24(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c7f24); }
 let mut pc: u32 = 0x4c7f24;
 loop { match pc {
 0x4c7f24 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c7f45); f_004cc436(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  { cpu.and8((cpu.ebx as u8), 0x4u8); }
  if cpu.zf { pc = 0x4c7f5c; continue; }
  pc = 0x4c7f4f; continue;
 }
 0x4c7f4f => {
  { let v: u32 = 0x200u32; cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c7f8a; continue;
 }
 0x4c7f5c => {
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c7f69); f_004cbd05(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and8((cpu.ebx as u8), 0x2u8); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4c7f75; continue; }
  pc = 0x4c7f70; continue;
 }
 0x4c7f70 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x4c7f7a; continue; }
  pc = 0x4c7f75; continue;
 }
 0x4c7f75 => {
  { let v: u32 = 0x80u32; cpu.edi = v; }
  pc = 0x4c7f7a; continue;
 }
 0x4c7f7a => {
  { cpu.and8((cpu.ebx as u8), 0x1u8); }
  if !cpu.zf { pc = 0x4c7f84; continue; }
  pc = 0x4c7f7f; continue;
 }
 0x4c7f7f => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x4c7f8a; continue; }
  pc = 0x4c7f84; continue;
 }
 0x4c7f84 => {
  { let v: u32 = cpu.edi | 0x100u32; cpu.edi = v; }
  pc = 0x4c7f8a; continue;
 }
 0x4c7f8a => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.sub32(cpu.ecx, cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.ecx = v; }
  { let v = cpu.rf64(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v = cpu.st(0); cpu.wf64(0x10u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c7fa3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c7fa3); }
 let mut pc: u32 = 0x4c7fa3;
 loop { match pc {
 0x4c7fa3 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d6b08u32; cpu.push(v); }
  { let v = 0x4c69c4u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x1cu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.r32(0x9b3c48u32), cpu.edi); }
  if !cpu.zf { pc = 0x4c8019; continue; }
  pc = 0x4c7fd3; continue;
 }
 0x4c7fd3 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x4d6b00u32; cpu.push(v); }
  { let v: u32 = 0x100u32; cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x4d511cu32); cpu.push(0x4c7feb); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c7ff7; continue; }
  pc = 0x4c7fef; continue;
 }
 0x4c7fef => {
  { let v: u32 = cpu.ebx; cpu.w32(0x9b3c48u32, v); }
  pc = 0x4c8019; continue;
 }
 0x4c7ff7 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x4d6afcu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x4d5120u32); cpu.push(0x4c8007); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c8131; continue; }
  pc = 0x4c800f; continue;
 }
 0x4c800f => {
  { let v: u32 = 0x2u32; cpu.w32(0x9b3c48u32, v); }
  pc = 0x4c8019; continue;
 }
 0x4c8019 => {
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.ebp)), cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4c802e; continue; }
  pc = 0x4c801e; continue;
 }
 0x4c801e => {
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c8029); f_004ccc07(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c802e; continue;
 }
 0x4c802e => {
  { let v: u32 = cpu.r32(0x9b3c48u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x4c8055; continue; }
  pc = 0x4c8038; continue;
 }
 0x4c8038 => {
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4d5120u32); cpu.push(0x4c8050); cpu.call(t);
  pc = 0x4c8133; continue;
 }
 0x4c8055 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x4c8131; continue; }
  pc = 0x4c805e; continue;
 }
 0x4c805e => {
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.ebp)), cpu.edi); }
  if !cpu.zf { pc = 0x4c806b; continue; }
  pc = 0x4c8063; continue;
 }
 0x4c8063 => {
  { let v: u32 = cpu.r32(0x9b3c40u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c806b; continue;
 }
 0x4c806b => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x8u32; cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4d5130u32); cpu.push(0x4c8088); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if cpu.zf { pc = 0x4c8131; continue; }
  pc = 0x4c8095; continue;
 }
 0x4c8095 => {
  { let v: u32 = cpu.edi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.ebx.wrapping_mul(1)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x3u32); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) & 0xfcu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.push(0x4c80a5); f_004c2920(cpu);
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c80c6; continue;
 }
 0x4c80c6 => {
  { cpu.sub32(cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)), cpu.edi); }
  if cpu.zf { pc = 0x4c8131; continue; }
  pc = 0x4c80cb; continue;
 }
 0x4c80cb => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4d5130u32); cpu.push(0x4c80e0); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c8131; continue; }
  pc = 0x4c80e4; continue;
 }
 0x4c80e4 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4d511cu32); cpu.push(0x4c80f6); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if cpu.zf { pc = 0x4c8131; continue; }
  pc = 0x4c80ff; continue;
 }
 0x4c80ff => {
  { cpu.and8(cpu.r8(0xdu32.wrapping_add(cpu.ebp)), 0x4u8); }
  if cpu.zf { pc = 0x4c8145; continue; }
  pc = 0x4c8105; continue;
 }
 0x4c8105 => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.ebp)), cpu.edi); }
  if cpu.zf { pc = 0x4c81c0; continue; }
  pc = 0x4c810e; continue;
 }
 0x4c810e => {
  { cpu.sub32(cpu.esi, cpu.r32(0x1cu32.wrapping_add(cpu.ebp))); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4c8131; continue; }
  pc = 0x4c8113; continue;
 }
 0x4c8113 => {
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4d511cu32); cpu.push(0x4c8129); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4c81c0; continue; }
  pc = 0x4c8131; continue;
 }
 0x4c8131 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4c8133; continue;
 }
 0x4c8133 => {
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c8145 => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x3u32); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) & 0xfcu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.push(0x4c8159); f_004c2920(cpu);
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c8179; continue;
 }
 0x4c8179 => {
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if cpu.zf { pc = 0x4c8131; continue; }
  pc = 0x4c817d; continue;
 }
 0x4c817d => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4d511cu32); cpu.push(0x4c8191); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c8131; continue; }
  pc = 0x4c8195; continue;
 }
 0x4c8195 => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.ebp)), cpu.edi); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.zf { pc = 0x4c81a0; continue; }
  pc = 0x4c819c; continue;
 }
 0x4c819c => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x4c81a6; continue;
 }
 0x4c81a0 => {
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  pc = 0x4c81a6; continue;
 }
 0x4c81a6 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x220u32; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4d5128u32); cpu.push(0x4c81b6); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if cpu.zf { pc = 0x4c8131; continue; }
  pc = 0x4c81c0; continue;
 }
 0x4c81c0 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x4c8133; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c80b3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c80b3); }
 let mut pc: u32 = 0x4c80b3;
 loop { match pc {
 0x4c80b3 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c80b7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c80b7); }
 let mut pc: u32 = 0x4c80b7;
 loop { match pc {
 0x4c80b7 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esp = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)), cpu.edi); }
  if cpu.zf { pc = 0x4c8131; continue; }
  pc = 0x4c80cb; continue;
 }
 0x4c80cb => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4d5130u32); cpu.push(0x4c80e0); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c8131; continue; }
  pc = 0x4c80e4; continue;
 }
 0x4c80e4 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4d511cu32); cpu.push(0x4c80f6); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if cpu.zf { pc = 0x4c8131; continue; }
  pc = 0x4c80ff; continue;
 }
 0x4c80ff => {
  { cpu.and8(cpu.r8(0xdu32.wrapping_add(cpu.ebp)), 0x4u8); }
  if cpu.zf { pc = 0x4c8145; continue; }
  pc = 0x4c8105; continue;
 }
 0x4c8105 => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.ebp)), cpu.edi); }
  if cpu.zf { pc = 0x4c81c0; continue; }
  pc = 0x4c810e; continue;
 }
 0x4c810e => {
  { cpu.sub32(cpu.esi, cpu.r32(0x1cu32.wrapping_add(cpu.ebp))); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4c8131; continue; }
  pc = 0x4c8113; continue;
 }
 0x4c8113 => {
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4d511cu32); cpu.push(0x4c8129); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4c81c0; continue; }
  pc = 0x4c8131; continue;
 }
 0x4c8131 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4c8133; continue;
 }
 0x4c8133 => {
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c8145 => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x3u32); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) & 0xfcu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.push(0x4c8159); f_004c2920(cpu);
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c8179; continue;
 }
 0x4c8179 => {
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if cpu.zf { pc = 0x4c8131; continue; }
  pc = 0x4c817d; continue;
 }
 0x4c817d => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4d511cu32); cpu.push(0x4c8191); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c8131; continue; }
  pc = 0x4c8195; continue;
 }
 0x4c8195 => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.ebp)), cpu.edi); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.zf { pc = 0x4c81a0; continue; }
  pc = 0x4c819c; continue;
 }
 0x4c819c => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x4c81a6; continue;
 }
 0x4c81a0 => {
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  pc = 0x4c81a6; continue;
 }
 0x4c81a6 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x220u32; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4d5128u32); cpu.push(0x4c81b6); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if cpu.zf { pc = 0x4c8131; continue; }
  pc = 0x4c81c0; continue;
 }
 0x4c81c0 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x4c8133; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c8167(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c8167); }
 let mut pc: u32 = 0x4c8167;
 loop { match pc {
 0x4c8167 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c816b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c816b); }
 let mut pc: u32 = 0x4c816b;
 loop { match pc {
 0x4c8131 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4c8133; continue;
 }
 0x4c8133 => {
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c816b => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esp = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if cpu.zf { pc = 0x4c8131; continue; }
  pc = 0x4c817d; continue;
 }
 0x4c817d => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4d511cu32); cpu.push(0x4c8191); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c8131; continue; }
  pc = 0x4c8195; continue;
 }
 0x4c8195 => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.ebp)), cpu.edi); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.zf { pc = 0x4c81a0; continue; }
  pc = 0x4c819c; continue;
 }
 0x4c819c => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x4c81a6; continue;
 }
 0x4c81a0 => {
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  pc = 0x4c81a6; continue;
 }
 0x4c81a6 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x220u32; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4d5128u32); cpu.push(0x4c81b6); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if cpu.zf { pc = 0x4c8131; continue; }
  pc = 0x4c81c0; continue;
 }
 0x4c81c0 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x4c8133; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c81c7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c81c7); }
 let mut pc: u32 = 0x4c81c7;
 loop { match pc {
 0x4c81c7 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x4c81d4; continue; }
  pc = 0x4c81d0; continue;
 }
 0x4c81d0 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c81d4 => {
  { let v = cpu.r32(0xd3e54cu32); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0xd3e764u32); cpu.push(v); }
  cpu.push(0x4c81f3); f_004cc98a(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4c8201; continue; }
  pc = 0x4c81fa; continue;
 }
 0x4c81fa => {
  { let v: u32 = 0x7fffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c8201 => {
  { let v: u32 = cpu.add32(cpu.eax, 0xfffffffeu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c8206(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c8206); }
 let mut pc: u32 = 0x4c8206;
 loop { match pc {
 0x4c8206 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x9b3b90u32); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x4c8267; continue; }
  pc = 0x4c8219; continue;
 }
 0x4c8219 => {
  { let v: u32 = cpu.r32(0x4d5128u32); cpu.ebx = v; }
  pc = 0x4c821f; continue;
 }
 0x4c821f => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x4c822b); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { cpu.sub32(cpu.ebp, cpu.edi); }
  if cpu.zf { pc = 0x4c826f; continue; }
  pc = 0x4c8231; continue;
 }
 0x4c8231 => {
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x4c8237); f_004c3a16(cpu);
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x4c826f; continue; }
  pc = 0x4c8240; continue;
 }
 0x4c8240 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x4c824d); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c826f; continue; }
  pc = 0x4c8251; continue;
 }
 0x4c8251 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x4c825b); f_004cd026(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4c821f; continue; }
  pc = 0x4c8267; continue;
 }
 0x4c8267 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4c8269; continue;
 }
 0x4c8269 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c826f => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x4c8269; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c8274(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c8274); }
 let mut pc: u32 = 0x4c8274;
 loop { match pc {
 0x4c8274 => {
  { let v: u32 = cpu.r32(0xd3f8c0u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x14u32; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  if !cpu.zf { pc = 0x4c8288; continue; }
  pc = 0x4c8281; continue;
 }
 0x4c8281 => {
  { let v: u32 = 0x200u32; cpu.eax = v; }
  pc = 0x4c828e; continue;
 }
 0x4c8288 => {
  { cpu.sub32(cpu.eax, cpu.esi); }
  if (cpu.sf == cpu.of) { pc = 0x4c8293; continue; }
  pc = 0x4c828c; continue;
 }
 0x4c828c => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x4c828e; continue;
 }
 0x4c828e => {
  { let v: u32 = cpu.eax; cpu.w32(0xd3f8c0u32, v); }
  pc = 0x4c8293; continue;
 }
 0x4c8293 => {
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c829b); f_004c4dc4(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xd3e8a4u32, v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4c82c7; continue; }
  pc = 0x4c82a6; continue;
 }
 0x4c82a6 => {
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0xd3f8c0u32, v); }
  cpu.push(0x4c82b4); f_004c4dc4(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xd3e8a4u32, v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4c82c7; continue; }
  pc = 0x4c82bf; continue;
 }
 0x4c82bf => {
  { let v = 0x1au32; cpu.push(v); }
  cpu.push(0x4c82c6); f_004c4d7b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c82c7; continue;
 }
 0x4c82c7 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = 0x4fee70u32; cpu.eax = v; }
  pc = 0x4c82ce; continue;
 }
 0x4c82ce => {
  { let v: u32 = cpu.r32(0xd3e8a4u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
  { let v: u32 = cpu.eax.wrapping_add(0x20u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, 0x4ff0f0u32); }
  if (cpu.sf != cpu.of) { pc = 0x4c82ce; continue; }
  pc = 0x4c82e4; continue;
 }
 0x4c82e4 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = 0x4fee80u32; cpu.edx = v; }
  pc = 0x4c82eb; continue;
 }
 0x4c82eb => {
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.esi, 5u32); cpu.esi = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0xd3e7a0u32.wrapping_add(cpu.esi.wrapping_mul(4))); cpu.esi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x4c830b; continue; }
  pc = 0x4c8307; continue;
 }
 0x4c8307 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4c830e; continue; }
  pc = 0x4c830b; continue;
 }
 0x4c830b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)) | 0xffffffffu32; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  pc = 0x4c830e; continue;
 }
 0x4c830e => {
  { let v: u32 = cpu.edx.wrapping_add(0x20u32); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.edx, 0x4feee0u32); }
  if (cpu.sf != cpu.of) { pc = 0x4c82eb; continue; }
  pc = 0x4c831a; continue;
 }
 0x4c831a => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c831c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c831c); }
 let mut pc: u32 = 0x4c831c;
 loop { match pc {
 0x4c831c => {
  cpu.push(0x4c8321); f_004c3b5b(cpu);
  { cpu.sub8(cpu.r8(0x9b3ba0u32), 0x0u8); }
  if cpu.zf { pc = 0x4c832f; continue; }
  pc = 0x4c832a; continue;
 }
 0x4c832a => {
  pc = 0x4cd26c; continue;
 }
 0x4c832f => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4cd26c => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  cpu.push(0x4cd277); f_004c5a9a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = 0x3u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.sub32(cpu.r32(0xd3f8c0u32), cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4cd2e0; continue; }
  pc = 0x4cd283; continue;
 }
 0x4cd283 => {
  { let v = cpu.esi; cpu.push(v); }
  pc = 0x4cd284; continue;
 }
 0x4cd284 => {
  { let v: u32 = cpu.r32(0xd3e8a4u32); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 2u32); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4cd2d6; continue; }
  pc = 0x4cd295; continue;
 }
 0x4cd295 => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.eax)), 0x83u8); }
  if cpu.zf { pc = 0x4cd2a8; continue; }
  pc = 0x4cd29b; continue;
 }
 0x4cd29b => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4cd2a1); f_004c2b3c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x4cd2a8; continue; }
  pc = 0x4cd2a7; continue;
 }
 0x4cd2a7 => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x4cd2a8; continue;
 }
 0x4cd2a8 => {
  { cpu.sub32(cpu.edi, 0x14u32); }
  if (cpu.sf != cpu.of) { pc = 0x4cd2d6; continue; }
  pc = 0x4cd2ad; continue;
 }
 0x4cd2ad => {
  { let v: u32 = cpu.r32(0xd3e8a4u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x20u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4d5148u32); cpu.push(0x4cd2bf); cpu.call(t);
  { let v: u32 = cpu.r32(0xd3e8a4u32); cpu.eax = v; }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.push(v); }
  cpu.push(0x4cd2cc); f_004c377e(cpu);
  { let v: u32 = cpu.r32(0xd3e8a4u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1))) & 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  pc = 0x4cd2d6; continue;
 }
 0x4cd2d6 => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0xd3f8c0u32)); }
  if (cpu.sf != cpu.of) { pc = 0x4cd284; continue; }
  pc = 0x4cd2df; continue;
 }
 0x4cd2df => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x4cd2e0; continue;
 }
 0x4cd2e0 => {
  { let v = 0x2u32; cpu.push(v); }
  cpu.push(0x4cd2e7); f_004c5afb(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c8330(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c8330); }
 let mut pc: u32 = 0x4c8330;
 loop { match pc {
 0x4c8330 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x4fee70u32; cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.cf { pc = 0x4c8354; continue; }
  pc = 0x4c833d; continue;
 }
 0x4c833d => {
  { cpu.sub32(cpu.eax, 0x4ff0d0u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x4c8354; continue; }
  pc = 0x4c8344; continue;
 }
 0x4c8344 => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 5u32); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0x1cu32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c8352); f_004c5a9a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c8354 => {
  { let v: u32 = cpu.add32(cpu.eax, 0x20u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4d51bcu32); cpu.push(0x4c835e); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c835f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c835f); }
 let mut pc: u32 = 0x4c835f;
 loop { match pc {
 0x4c835f => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x14u32); }
  if (cpu.sf == cpu.of) { pc = 0x4c8373; continue; }
  pc = 0x4c8368; continue;
 }
 0x4c8368 => {
  { let v: u32 = cpu.add32(cpu.eax, 0x1cu32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c8371); f_004c5a9a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c8373 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0x20u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4d51bcu32); cpu.push(0x4c8381); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c8382(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c8382); }
 let mut pc: u32 = 0x4c8382;
 loop { match pc {
 0x4c8382 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x4fee70u32; cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.cf { pc = 0x4c83a6; continue; }
  pc = 0x4c838f; continue;
 }
 0x4c838f => {
  { cpu.sub32(cpu.eax, 0x4ff0d0u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x4c83a6; continue; }
  pc = 0x4c8396; continue;
 }
 0x4c8396 => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 5u32); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0x1cu32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c83a4); f_004c5afb(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c83a6 => {
  { let v: u32 = cpu.add32(cpu.eax, 0x20u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4d5134u32); cpu.push(0x4c83b0); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c83b1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c83b1); }
 let mut pc: u32 = 0x4c83b1;
 loop { match pc {
 0x4c83b1 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x14u32); }
  if (cpu.sf == cpu.of) { pc = 0x4c83c5; continue; }
  pc = 0x4c83ba; continue;
 }
 0x4c83ba => {
  { let v: u32 = cpu.add32(cpu.eax, 0x1cu32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c83c3); f_004c5afb(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c83c5 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0x20u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4d5134u32); cpu.push(0x4c83d3); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c83d4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c83d4); }
 let mut pc: u32 = 0x4c83d4;
 loop { match pc {
 0x4c83d4 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x4c83e1); f_004cbf61(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x4c845d; continue; }
  pc = 0x4c83e6; continue;
 }
 0x4c83e6 => {
  { cpu.sub32(cpu.esi, 0x4fee90u32); }
  if !cpu.zf { pc = 0x4c83f2; continue; }
  pc = 0x4c83ee; continue;
 }
 0x4c83ee => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x4c83fd; continue;
 }
 0x4c83f2 => {
  { cpu.sub32(cpu.esi, 0x4feeb0u32); }
  if !cpu.zf { pc = 0x4c845d; continue; }
  pc = 0x4c83fa; continue;
 }
 0x4c83fa => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x4c83fd; continue;
 }
 0x4c83fd => {
  { let v: u32 = cpu.inc32(cpu.r32(0x9b3c4cu32)); cpu.w32(0x9b3c4cu32, v); }
  { cpu.and16(cpu.r16(0xcu32.wrapping_add(cpu.esi)), 0x10cu16); }
  if !cpu.zf { pc = 0x4c845d; continue; }
  pc = 0x4c840b; continue;
 }
 0x4c840b => {
  { cpu.sub32(cpu.r32(0x9b3c50u32.wrapping_add(cpu.eax.wrapping_mul(4))), 0x0u32); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x9b3c50u32.wrapping_add(cpu.eax.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = 0x1000u32; cpu.ebx = v; }
  if !cpu.zf { pc = 0x4c8443; continue; }
  pc = 0x4c8423; continue;
 }
 0x4c8423 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4c8429); f_004c3a16(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  if !cpu.zf { pc = 0x4c8443; continue; }
  pc = 0x4c8430; continue;
 }
 0x4c8430 => {
  { let v: u32 = 0x14u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  pc = 0x4c8450; continue;
 }
 0x4c8443 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  pc = 0x4c8450; continue;
 }
 0x4c8450 => {
  { let v: u16 = cpu.or16(cpu.r16(0xcu32.wrapping_add(cpu.esi)), 0x1102u16); cpu.w16(0xcu32.wrapping_add(cpu.esi), v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c845d => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c8461(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c8461); }
 let mut pc: u32 = 0x4c8461;
 loop { match pc {
 0x4c8461 => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.esp)), 0x0u32); }
  { let v = cpu.esi; cpu.push(v); }
  if cpu.zf { pc = 0x4c8489; continue; }
  pc = 0x4c8469; continue;
 }
 0x4c8469 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.and8(cpu.r8(0xdu32.wrapping_add(cpu.esi)), 0x10u8); }
  if cpu.zf { pc = 0x4c8489; continue; }
  pc = 0x4c8473; continue;
 }
 0x4c8473 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c8479); f_004c3aff(cpu);
  { let v: u8 = cpu.r8(0xdu32.wrapping_add(cpu.esi)) & 0xeeu8; cpu.w8(0xdu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)) & 0x0u32; cpu.w32(0x18u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) & 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.and32(cpu.r32(0x8u32.wrapping_add(cpu.esi)), 0x0u32); cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c8489; continue;
 }
 0x4c8489 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c848b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c848b); }
 let mut pc: u32 = 0x4c848b;
 loop { match pc {
 0x4c848b => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.r32(0xd3e8a0u32)); }
  if !cpu.cf { pc = 0x4c84d0; continue; }
  pc = 0x4c8498; continue;
 }
 0x4c8498 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0xd3e7a0u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4))), 0x1u8); }
  if cpu.zf { pc = 0x4c84d0; continue; }
  pc = 0x4c84b3; continue;
 }
 0x4c84b3 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c84ba); f_004cd54d(cpu);
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c84c0); f_004c84e8(cpu);
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  cpu.push(0x4c84c8); f_004cd5ac(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c84d0 => {
  cpu.push(0x4c84d5); f_004c3da3(cpu);
  { let v: u32 = 0x9u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x4c84e0); f_004c3dac(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) & 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c84e8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c84e8); }
 let mut pc: u32 = 0x4c84e8;
 loop { match pc {
 0x4c84e8 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c84f4); f_004cd50b(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x4c8536; continue; }
  pc = 0x4c84fa; continue;
 }
 0x4c84fa => {
  { cpu.sub32(cpu.esi, 0x1u32); }
  if cpu.zf { pc = 0x4c8504; continue; }
  pc = 0x4c84ff; continue;
 }
 0x4c84ff => {
  { cpu.sub32(cpu.esi, 0x2u32); }
  if !cpu.zf { pc = 0x4c851a; continue; }
  pc = 0x4c8504; continue;
 }
 0x4c8504 => {
  { let v = 0x2u32; cpu.push(v); }
  cpu.push(0x4c850b); f_004cd50b(cpu);
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  cpu.push(0x4c8514); f_004cd50b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x4c8536; continue; }
  pc = 0x4c851a; continue;
 }
 0x4c851a => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c8520); f_004cd50b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4d5124u32); cpu.push(0x4c8528); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4c8536; continue; }
  pc = 0x4c852c; continue;
 }
 0x4c852c => {
  let t = cpu.r32(0x4d50acu32); cpu.push(0x4c8532); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x4c8538; continue;
 }
 0x4c8536 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x4c8538; continue;
 }
 0x4c8538 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c853e); f_004cd48c(cpu);
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.esi & 0x1fu32; cpu.esi = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 5u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xd3e7a0u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4))) & 0x0u8; cpu.w8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x4c8566; continue; }
  pc = 0x4c855a; continue;
 }
 0x4c855a => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4c8560); f_004c3d30(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x4c8568; continue;
 }
 0x4c8566 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4c8568; continue;
 }
 0x4c8568 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c856b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c856b); }
 let mut pc: u32 = 0x4c856b;
 loop { match pc {
 0x4c856b => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and8((cpu.eax as u8), 0x83u8); }
  if cpu.zf { pc = 0x4c8594; continue; }
  pc = 0x4c8577; continue;
 }
 0x4c8577 => {
  { cpu.and8((cpu.eax as u8), 0x8u8); }
  if cpu.zf { pc = 0x4c8594; continue; }
  pc = 0x4c857b; continue;
 }
 0x4c857b => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x4c8583); f_004c377e(cpu);
  { let v: u16 = cpu.r16(0xcu32.wrapping_add(cpu.esi)) & 0xfbf7u16; cpu.w16(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  pc = 0x4c8594; continue;
 }
 0x4c8594 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c8596(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c8596); }
 let mut pc: u32 = 0x4c8596;
 loop { match pc {
 0x4c8596 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x9b3ed4u32); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0x61u8); }
  if cpu.zf { pc = 0x4c85cf; continue; }
  pc = 0x4c85b5; continue;
 }
 0x4c85b5 => {
  { cpu.sub8((cpu.eax as u8), 0x72u8); }
  if cpu.zf { pc = 0x4c85c8; continue; }
  pc = 0x4c85b9; continue;
 }
 0x4c85b9 => {
  { cpu.sub8((cpu.eax as u8), 0x77u8); }
  if !cpu.zf { pc = 0x4c86e3; continue; }
  pc = 0x4c85c1; continue;
 }
 0x4c85c1 => {
  { let v: u32 = 0x301u32; cpu.ecx = v; }
  pc = 0x4c85d4; continue;
 }
 0x4c85c8 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.esi | 0x1u32; cpu.esi = v; }
  pc = 0x4c85d7; continue;
 }
 0x4c85cf => {
  { let v: u32 = 0x109u32; cpu.ecx = v; }
  pc = 0x4c85d4; continue;
 }
 0x4c85d4 => {
  { let v: u32 = cpu.esi | 0x2u32; cpu.esi = v; }
  pc = 0x4c85d7; continue;
 }
 0x4c85d7 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  pc = 0x4c85da; continue;
 }
 0x4c85da => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.edi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub8((cpu.eax as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x4c86c9; continue; }
  pc = 0x4c85e6; continue;
 }
 0x4c85e6 => {
  { cpu.sub32(cpu.edx, cpu.ebx); }
  if cpu.zf { pc = 0x4c86c9; continue; }
  pc = 0x4c85ee; continue;
 }
 0x4c85ee => {
  { let v: u32 = (cpu.eax as u8) as i8 as i32 as u32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x54u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4c8668; continue; }
  pc = 0x4c85f6; continue;
 }
 0x4c85f6 => {
  if cpu.zf { pc = 0x4c8658; continue; }
  pc = 0x4c85f8; continue;
 }
 0x4c85f8 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x2bu32); cpu.eax = v; }
  if cpu.zf { pc = 0x4c8642; continue; }
  pc = 0x4c85fd; continue;
 }
 0x4c85fd => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x19u32); cpu.eax = v; }
  if cpu.zf { pc = 0x4c8638; continue; }
  pc = 0x4c8602; continue;
 }
 0x4c8602 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0xeu32); cpu.eax = v; }
  if cpu.zf { pc = 0x4c8623; continue; }
  pc = 0x4c8607; continue;
 }
 0x4c8607 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x4c86ba; continue; }
  pc = 0x4c860e; continue;
 }
 0x4c860e => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if !cpu.zf { pc = 0x4c86ba; continue; }
  pc = 0x4c8617; continue;
 }
 0x4c8617 => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx | 0x20u32; cpu.ecx = v; }
  pc = 0x4c85da; continue;
 }
 0x4c8623 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if !cpu.zf { pc = 0x4c86ba; continue; }
  pc = 0x4c862c; continue;
 }
 0x4c862c => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx | 0x10u32; cpu.ecx = v; }
  pc = 0x4c85da; continue;
 }
 0x4c8638 => {
  { cpu.and8((cpu.ecx as u8), 0x40u8); }
  if !cpu.zf { pc = 0x4c86ba; continue; }
  pc = 0x4c863d; continue;
 }
 0x4c863d => {
  { let v: u32 = cpu.ecx | 0x40u32; cpu.ecx = v; }
  pc = 0x4c85da; continue;
 }
 0x4c8642 => {
  { cpu.and8((cpu.ecx as u8), 0x2u8); }
  if !cpu.zf { pc = 0x4c86ba; continue; }
  pc = 0x4c8647; continue;
 }
 0x4c8647 => {
  { let v: u32 = cpu.ecx & 0xfffffffeu32; cpu.ecx = v; }
  { let v: u32 = cpu.esi & 0xfffffffcu32; cpu.esi = v; }
  { let v: u32 = cpu.ecx | 0x2u32; cpu.ecx = v; }
  { let v: u32 = cpu.esi | 0x80u32; cpu.esi = v; }
  pc = 0x4c85da; continue;
 }
 0x4c8658 => {
  { let v: u32 = 0x1000u32; cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.ecx); }
  if !cpu.zf { pc = 0x4c86ba; continue; }
  pc = 0x4c8661; continue;
 }
 0x4c8661 => {
  { let v: u32 = cpu.ecx | cpu.eax; cpu.ecx = v; }
  pc = 0x4c85da; continue;
 }
 0x4c8668 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x62u32); cpu.eax = v; }
  if cpu.zf { pc = 0x4c86b5; continue; }
  pc = 0x4c866d; continue;
 }
 0x4c866d => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x4c869e; continue; }
  pc = 0x4c8670; continue;
 }
 0x4c8670 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0xbu32); cpu.eax = v; }
  if cpu.zf { pc = 0x4c8687; continue; }
  pc = 0x4c8675; continue;
 }
 0x4c8675 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x6u32); cpu.eax = v; }
  if !cpu.zf { pc = 0x4c86ba; continue; }
  pc = 0x4c867a; continue;
 }
 0x4c867a => {
  { cpu.and8(((cpu.ecx >> 8) as u8), 0xc0u8); }
  if !cpu.zf { pc = 0x4c86ba; continue; }
  pc = 0x4c867f; continue;
 }
 0x4c867f => {
  { let v: u8 = ((cpu.ecx >> 8) as u8) | 0x40u8; cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  pc = 0x4c85da; continue;
 }
 0x4c8687 => {
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if !cpu.zf { pc = 0x4c86ba; continue; }
  pc = 0x4c868c; continue;
 }
 0x4c868c => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi & 0xffffbfffu32; cpu.esi = v; }
  pc = 0x4c85da; continue;
 }
 0x4c869e => {
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if !cpu.zf { pc = 0x4c86ba; continue; }
  pc = 0x4c86a3; continue;
 }
 0x4c86a3 => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi | 0x4000u32; cpu.esi = v; }
  pc = 0x4c85da; continue;
 }
 0x4c86b5 => {
  { cpu.and8(((cpu.ecx >> 8) as u8), 0xc0u8); }
  if cpu.zf { pc = 0x4c86c1; continue; }
  pc = 0x4c86ba; continue;
 }
 0x4c86ba => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  pc = 0x4c85da; continue;
 }
 0x4c86c1 => {
  { let v: u8 = ((cpu.ecx >> 8) as u8) | 0x80u8; cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  pc = 0x4c85da; continue;
 }
 0x4c86c9 => {
  { let v = 0x1a4u32; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c86da); f_004cd5ce(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if (cpu.sf == cpu.of) { pc = 0x4c86e7; continue; }
  pc = 0x4c86e3; continue;
 }
 0x4c86e3 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4c8701; continue;
 }
 0x4c86e7 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x9b3c4cu32)); cpu.w32(0x9b3c4cu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x1cu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.eax), v); }
  pc = 0x4c8701; continue;
 }
 0x4c8701 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c8706(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c8706); }
 let mut pc: u32 = 0x4c8706;
 loop { match pc {
 0x4c8706 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  cpu.push(0x4c8714); f_004c5a9a(cpu);
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { cpu.sub32(cpu.r32(0xd3f8c0u32), cpu.ebx); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4c87c0; continue; }
  pc = 0x4c8723; continue;
 }
 0x4c8723 => {
  { let v: u32 = cpu.r32(0xd3e8a4u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x4c8766; continue; }
  pc = 0x4c872f; continue;
 }
 0x4c872f => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.eax)), 0x83u8); }
  if !cpu.zf { pc = 0x4c8756; continue; }
  pc = 0x4c8735; continue;
 }
 0x4c8735 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c873c); f_004c835f(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xd3e8a4u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.eax = v; }
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.eax)), 0x83u8); }
  if cpu.zf { pc = 0x4c8761; continue; }
  pc = 0x4c874d; continue;
 }
 0x4c874d => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c8754); f_004c83b1(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c8756; continue;
 }
 0x4c8756 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.r32(0xd3f8c0u32)); }
  if (cpu.sf != cpu.of) { pc = 0x4c8723; continue; }
  pc = 0x4c875f; continue;
 }
 0x4c875f => {
  pc = 0x4c87c0; continue;
 }
 0x4c8761 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.edi = v; }
  pc = 0x4c87aa; continue;
 }
 0x4c8766 => {
  { let v = 0x38u32; cpu.push(v); }
  { let v: u32 = cpu.shl32(cpu.esi, 2u32); cpu.esi = v; }
  cpu.push(0x4c8770); f_004c3a16(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xd3e8a4u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0xd3e8a4u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x4c87c0; continue; }
  pc = 0x4c8786; continue;
 }
 0x4c8786 => {
  { let v: u32 = cpu.eax.wrapping_add(0x20u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4d5144u32); cpu.push(0x4c8790); cpu.call(t);
  { let v: u32 = cpu.r32(0xd3e8a4u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x20u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4d51bcu32); cpu.push(0x4c87a2); cpu.call(t);
  { let v: u32 = cpu.r32(0xd3e8a4u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.edi = v; }
  pc = 0x4c87aa; continue;
 }
 0x4c87aa => {
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x4c87c0; continue; }
  pc = 0x4c87ae; continue;
 }
 0x4c87ae => {
  { let v: u32 = cpu.or32(cpu.r32(0x10u32.wrapping_add(cpu.edi)), 0xffffffffu32); cpu.w32(0x10u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x1cu32.wrapping_add(cpu.edi), v); }
  pc = 0x4c87c0; continue;
 }
 0x4c87c0 => {
  { let v = 0x2u32; cpu.push(v); }
  cpu.push(0x4c87c7); f_004c5afb(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c87ce(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c87ce); }
 let mut pc: u32 = 0x4c87ce;
 loop { match pc {
 0x4c87ce => {
  { cpu.sub32(cpu.r32(0x9b3d10u32), 0x0u32); }
  if !cpu.zf { pc = 0x4c87fb; continue; }
  pc = 0x4c87d7; continue;
 }
 0x4c87d7 => {
  { let v = 0xbu32; cpu.push(v); }
  cpu.push(0x4c87de); f_004c5a9a(cpu);
  { cpu.sub32(cpu.r32(0x9b3d10u32), 0x0u32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4c87f3; continue; }
  pc = 0x4c87e8; continue;
 }
 0x4c87e8 => {
  cpu.push(0x4c87ed); f_004c87fc(cpu);
  { let v: u32 = cpu.inc32(cpu.r32(0x9b3d10u32)); cpu.w32(0x9b3d10u32, v); }
  pc = 0x4c87f3; continue;
 }
 0x4c87f3 => {
  { let v = 0xbu32; cpu.push(v); }
  cpu.push(0x4c87fa); f_004c5afb(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c87fb; continue;
 }
 0x4c87fb => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c87fc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c87fc); }
 let mut pc: u32 = 0x4c87fc;
 loop { match pc {
 0x4c87fc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0xcu32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x4c8812); f_004c5a9a(cpu);
  { let v: u32 = cpu.r32(0x4ff198u32) | 0xffffffffu32; cpu.w32(0x4ff198u32, v); }
  { let v: u32 = cpu.r32(0x4ff188u32) | 0xffffffffu32; cpu.w32(0x4ff188u32, v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x9b3c58u32, v); }
  { let v: u32 = 0x4d6b60u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x4c8832); f_004c29f1(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if !cpu.zf { pc = 0x4c893a; continue; }
  pc = 0x4c883d; continue;
 }
 0x4c883d => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4c8843); f_004c5afb(cpu);
  { let v: u32 = 0x9b3c60u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  let t = cpu.r32(0x4d51d4u32); cpu.push(0x4c8850); cpu.call(t);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x4c8a7e; continue; }
  pc = 0x4c8859; continue;
 }
 0x4c8859 => {
  { let v: u32 = cpu.r32(0x9b3c60u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x9b3cb4u32); cpu.ecx = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, 0x3cu32); cpu.eax = v; }
  { cpu.sub16(cpu.r16(0x9b3ca6u32), (cpu.ebx as u16)); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4ff0f0u32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x9b3c58u32, v); }
  if cpu.zf { pc = 0x4c888a; continue; }
  pc = 0x4c887e; continue;
 }
 0x4c887e => {
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.imul2_32(cpu.esi, 0x3cu32); cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4ff0f0u32, v); }
  pc = 0x4c888a; continue;
 }
 0x4c888a => {
  { cpu.sub16(cpu.r16(0x9b3cfau32), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x4c88ae; continue; }
  pc = 0x4c8893; continue;
 }
 0x4c8893 => {
  { let v: u32 = cpu.r32(0x9b3d08u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x4c88ae; continue; }
  pc = 0x4c889c; continue;
 }
 0x4c889c => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4ff0f4u32, v); }
  { let v: u32 = cpu.imul2_32(cpu.eax, 0x3cu32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4ff0f8u32, v); }
  pc = 0x4c88ba; continue;
 }
 0x4c88ae => {
  { let v: u32 = cpu.ebx; cpu.w32(0x4ff0f4u32, v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4ff0f8u32, v); }
  pc = 0x4c88ba; continue;
 }
 0x4c88ba => {
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4d5128u32); cpu.esi = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x3fu32; cpu.push(v); }
  { let v: u32 = 0x220u32; cpu.edi = v; }
  { let v = cpu.r32(0x4ff17cu32); cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x9b3c64u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x9b3c40u32); cpu.push(v); }
  let t = cpu.esi; cpu.push(0x4c88e2); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c88f6; continue; }
  pc = 0x4c88e6; continue;
 }
 0x4c88e6 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if !cpu.zf { pc = 0x4c88f6; continue; }
  pc = 0x4c88eb; continue;
 }
 0x4c88eb => {
  { let v: u32 = cpu.r32(0x4ff17cu32); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x3fu32.wrapping_add(cpu.eax)) & 0x0u8; cpu.w8(0x3fu32.wrapping_add(cpu.eax), v); }
  pc = 0x4c88fe; continue;
 }
 0x4c88f6 => {
  { let v: u32 = cpu.r32(0x4ff17cu32); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) & 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4c88fe; continue;
 }
 0x4c88fe => {
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x3fu32; cpu.push(v); }
  { let v = cpu.r32(0x4ff180u32); cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x9b3cb8u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x9b3c40u32); cpu.push(v); }
  let t = cpu.esi; cpu.push(0x4c891b); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c8a6d; continue; }
  pc = 0x4c8923; continue;
 }
 0x4c8923 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if !cpu.zf { pc = 0x4c8a6d; continue; }
  pc = 0x4c892c; continue;
 }
 0x4c892c => {
  { let v: u32 = cpu.r32(0x4ff180u32); cpu.eax = v; }
  { let v: u8 = cpu.and8(cpu.r8(0x3fu32.wrapping_add(cpu.eax)), 0x0u8); cpu.w8(0x3fu32.wrapping_add(cpu.eax), v); }
  pc = 0x4c8a7e; continue;
 }
 0x4c893a => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.esi)), 0x0u8); }
  if cpu.zf { pc = 0x4c8a77; continue; }
  pc = 0x4c8943; continue;
 }
 0x4c8943 => {
  { let v: u32 = cpu.r32(0x9b3d0cu32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x4c895d; continue; }
  pc = 0x4c894c; continue;
 }
 0x4c894c => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c8953); f_004c5b10(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x4c8a77; continue; }
  pc = 0x4c895d; continue;
 }
 0x4c895d => {
  { let v = cpu.r32(0x9b3d0cu32); cpu.push(v); }
  cpu.push(0x4c8968); f_004c377e(cpu);
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c896e); f_004c7e00(cpu);
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c8975); f_004c3a16(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = cpu.eax; cpu.w32(0x9b3d0cu32, v); }
  if cpu.zf { pc = 0x4c8a77; continue; }
  pc = 0x4c8985; continue;
 }
 0x4c8985 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c898c); f_004ca6c0(cpu);
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4c8992); f_004c5afb(cpu);
  { let v = 0x3u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x4ff17cu32); cpu.push(v); }
  cpu.push(0x4c89a0); f_004c2670(cpu);
  { let v: u32 = cpu.r32(0x4ff17cu32); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x3u32); cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.eax)) & 0x0u8; cpu.w8(0x3u32.wrapping_add(cpu.eax), v); }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.esi)), 0x2du8); }
  if !cpu.zf { pc = 0x4c89bc; continue; }
  pc = 0x4c89b4; continue;
 }
 0x4c89b4 => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x4c89bc; continue;
 }
 0x4c89bc => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c89c2); f_004c2486(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u8 = 0x30u8; cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.imul2_32(cpu.ecx, 0xe10u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4ff0f0u32, v); }
  pc = 0x4c89d3; continue;
 }
 0x4c89d3 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0x2bu8); }
  if cpu.zf { pc = 0x4c89e1; continue; }
  pc = 0x4c89d9; continue;
 }
 0x4c89d9 => {
  { cpu.sub8((cpu.eax as u8), (cpu.ebx as u8)); }
  if (cpu.sf != cpu.of) { pc = 0x4c89e4; continue; }
  pc = 0x4c89dd; continue;
 }
 0x4c89dd => {
  { cpu.sub8((cpu.eax as u8), 0x39u8); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4c89e4; continue; }
  pc = 0x4c89e1; continue;
 }
 0x4c89e1 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x4c89d3; continue;
 }
 0x4c89e4 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.esi)), 0x3au8); }
  if !cpu.zf { pc = 0x4c8a37; continue; }
  pc = 0x4c89e9; continue;
 }
 0x4c89e9 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c89f0); f_004c2486(cpu);
  { let v: u32 = cpu.imul2_32(cpu.eax, 0x3cu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4ff0f0u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4ff0f0u32, v); }
  pc = 0x4c8a02; continue;
 }
 0x4c8a02 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), (cpu.ebx as u8)); }
  if (cpu.sf != cpu.of) { pc = 0x4c8a0f; continue; }
  pc = 0x4c8a08; continue;
 }
 0x4c8a08 => {
  { cpu.sub8((cpu.eax as u8), 0x39u8); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4c8a0f; continue; }
  pc = 0x4c8a0c; continue;
 }
 0x4c8a0c => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x4c8a02; continue;
 }
 0x4c8a0f => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.esi)), 0x3au8); }
  if !cpu.zf { pc = 0x4c8a37; continue; }
  pc = 0x4c8a14; continue;
 }
 0x4c8a14 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c8a1b); f_004c2486(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4ff0f0u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4ff0f0u32, v); }
  pc = 0x4c8a2a; continue;
 }
 0x4c8a2a => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), (cpu.ebx as u8)); }
  if (cpu.sf != cpu.of) { pc = 0x4c8a37; continue; }
  pc = 0x4c8a30; continue;
 }
 0x4c8a30 => {
  { cpu.sub8((cpu.eax as u8), 0x39u8); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4c8a37; continue; }
  pc = 0x4c8a34; continue;
 }
 0x4c8a34 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x4c8a2a; continue;
 }
 0x4c8a37 => {
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x4c8a45; continue; }
  pc = 0x4c8a3d; continue;
 }
 0x4c8a3d => {
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4ff0f0u32, v); }
  pc = 0x4c8a45; continue;
 }
 0x4c8a45 => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) as i8 as i32 as u32; cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0x4ff0f4u32, v); }
  if cpu.zf { pc = 0x4c8a6d; continue; }
  pc = 0x4c8a51; continue;
 }
 0x4c8a51 => {
  { let v = 0x3u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x4ff180u32); cpu.push(v); }
  cpu.push(0x4c8a5f); f_004c2670(cpu);
  { let v: u32 = cpu.r32(0x4ff180u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u8 = cpu.and8(cpu.r8(0x3u32.wrapping_add(cpu.eax)), 0x0u8); cpu.w8(0x3u32.wrapping_add(cpu.eax), v); }
  pc = 0x4c8a7e; continue;
 }
 0x4c8a6d => {
  { let v: u32 = cpu.r32(0x4ff180u32); cpu.eax = v; }
  { let v: u8 = cpu.and8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4c8a7e; continue;
 }
 0x4c8a77 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4c8a7d); f_004c5afb(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c8a7e; continue;
 }
 0x4c8a7e => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c8a83(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c8a83); }
 let mut pc: u32 = 0x4c8a83;
 loop { match pc {
 0x4c8a83 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0xbu32; cpu.push(v); }
  cpu.push(0x4c8a8b); f_004c5a9a(cpu);
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x4c8a94); f_004c8aa4(cpu);
  { let v = 0xbu32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  cpu.push(0x4c8a9d); f_004c5afb(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c8aa4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c8aa4); }
 let mut pc: u32 = 0x4c8aa4;
 loop { match pc {
 0x4c8aa4 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.r32(0x4ff0f4u32), cpu.edi); }
  if !cpu.zf { pc = 0x4c8ab8; continue; }
  pc = 0x4c8ab1; continue;
 }
 0x4c8ab1 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4c8c04; continue;
 }
 0x4c8ab8 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x4ff188u32)); }
  if !cpu.zf { pc = 0x4c8ad6; continue; }
  pc = 0x4c8aca; continue;
 }
 0x4c8aca => {
  { cpu.sub32(cpu.eax, cpu.r32(0x4ff198u32)); }
  if cpu.zf { pc = 0x4c8bd8; continue; }
  pc = 0x4c8ad6; continue;
 }
 0x4c8ad6 => {
  { cpu.sub32(cpu.r32(0x9b3c58u32), cpu.edi); }
  if cpu.zf { pc = 0x4c8bae; continue; }
  pc = 0x4c8ae2; continue;
 }
 0x4c8ae2 => {
  { let v: u32 = cpu.r16(0x9b3d06u32) as u32; cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { cpu.sub16(cpu.r16(0x9b3cf8u32), (cpu.edi as u16)); }
  { let v: u32 = cpu.r16(0x9b3d04u32) as u32; cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r16(0x9b3d02u32) as u32; cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r16(0x9b3d00u32) as u32; cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  if !cpu.zf { pc = 0x4c8b28; continue; }
  pc = 0x4c8b0b; continue;
 }
 0x4c8b0b => {
  { let v: u32 = cpu.r16(0x9b3cfcu32) as u32; cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r16(0x9b3cfeu32) as u32; cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r16(0x9b3cfau32) as u32; cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  pc = 0x4c8b3c; continue;
 }
 0x4c8b28 => {
  { let v: u32 = cpu.r16(0x9b3cfeu32) as u32; cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r16(0x9b3cfau32) as u32; cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x4c8b3c; continue;
 }
 0x4c8b3c => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4c8b42); f_004c8c50(cpu);
  { let v: u32 = cpu.r16(0x9b3cb2u32) as u32; cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x2cu32); cpu.esp = v; }
  { cpu.sub16(cpu.r16(0x9b3ca4u32), (cpu.edi as u16)); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r16(0x9b3cb0u32) as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r16(0x9b3caeu32) as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r16(0x9b3cacu32) as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  if !cpu.zf { pc = 0x4c8b96; continue; }
  pc = 0x4c8b6e; continue;
 }
 0x4c8b6e => {
  { let v: u32 = cpu.r16(0x9b3ca8u32) as u32; cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r16(0x9b3caau32) as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r16(0x9b3ca6u32) as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  pc = 0x4c8b8b; continue;
 }
 0x4c8b8b => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4c8b91); f_004c8c50(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x2cu32); cpu.esp = v; }
  pc = 0x4c8bd8; continue;
 }
 0x4c8b96 => {
  { let v: u32 = cpu.r16(0x9b3caau32) as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r16(0x9b3ca6u32) as u32; cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x4c8b8b; continue;
 }
 0x4c8bae => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4c8bc0); f_004c8c50(cpu);
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x5u32; cpu.push(v); }
  { let v = 0xau32; cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4c8bd5); f_004c8c50(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x58u32); cpu.esp = v; }
  pc = 0x4c8bd8; continue;
 }
 0x4c8bd8 => {
  { let v: u32 = cpu.r32(0x4ff18cu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4ff19cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x4c8c08; continue; }
  pc = 0x4c8bea; continue;
 }
 0x4c8bea => {
  { cpu.sub32(cpu.ecx, cpu.edx); }
  if (cpu.sf != cpu.of) { pc = 0x4c8ab1; continue; }
  pc = 0x4c8bf2; continue;
 }
 0x4c8bf2 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4c8ab1; continue; }
  pc = 0x4c8bfa; continue;
 }
 0x4c8bfa => {
  { cpu.sub32(cpu.ecx, cpu.edx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4c8c1c; continue; }
  pc = 0x4c8bfe; continue;
 }
 0x4c8bfe => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x4c8c1c; continue; }
  pc = 0x4c8c02; continue;
 }
 0x4c8c02 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  pc = 0x4c8c04; continue;
 }
 0x4c8c04 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c8c08 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x4c8c02; continue; }
  pc = 0x4c8c0c; continue;
 }
 0x4c8c0c => {
  { cpu.sub32(cpu.ecx, cpu.edx); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4c8c02; continue; }
  pc = 0x4c8c10; continue;
 }
 0x4c8c10 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4c8c1c; continue; }
  pc = 0x4c8c14; continue;
 }
 0x4c8c14 => {
  { cpu.sub32(cpu.ecx, cpu.edx); }
  if (cpu.sf != cpu.of) { pc = 0x4c8ab1; continue; }
  pc = 0x4c8c1c; continue;
 }
 0x4c8c1c => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, 0x3cu32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x4u32.wrapping_add(cpu.esi))); cpu.eax = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, 0x3cu32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.esi))); cpu.eax = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, 0x3e8u32); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.edx); }
  if !cpu.zf { pc = 0x4c8c43; continue; }
  pc = 0x4c8c34; continue;
 }
 0x4c8c34 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x4ff190u32)); }
  { let v: u8 = ((cpu.sf == cpu.of)) as u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  pc = 0x4c8c3f; continue;
 }
 0x4c8c3f => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  pc = 0x4c8c04; continue;
 }
 0x4c8c43 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x4ff1a0u32)); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  pc = 0x4c8c3f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c8c50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c8c50); }
 let mut pc: u32 = 0x4c8c50;
 loop { match pc {
 0x4c8c50 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0x1u32); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  if !cpu.zf { pc = 0x4c8ceb; continue; }
  pc = 0x4c8c62; continue;
 }
 0x4c8c62 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.and32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), 0x3u32); cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  if !cpu.zf { pc = 0x4c8c7b; continue; }
  pc = 0x4c8c70; continue;
 }
 0x4c8c70 => {
  { let v: u32 = cpu.shl32(cpu.esi, 2u32); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x4ff584u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  pc = 0x4c8c84; continue;
 }
 0x4c8c7b => {
  { let v: u32 = cpu.shl32(cpu.esi, 2u32); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x4ff5b8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  pc = 0x4c8c84; continue;
 }
 0x4c8c84 => {
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.imul2_32(cpu.edx, 0x16du32); cpu.edx = v; }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.sar32(cpu.eax, 2u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v = 0x7u32; cpu.push(v); }
  { let v: u32 = cpu.edi.wrapping_add(cpu.eax); cpu.edi = v; }
  { let v: u32 = 0xffff9c25u32.wrapping_add(cpu.edx).wrapping_add(cpu.edi.wrapping_mul(1)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.edi; cpu.idiv32(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.sub32(cpu.edx, cpu.r32(0x1cu32.wrapping_add(cpu.ebp))); }
  if (cpu.sf == cpu.of) { pc = 0x4c8cbe; continue; }
  pc = 0x4c8cb0; continue;
 }
 0x4c8cb0 => {
  { let v: u32 = cpu.imul2_32(cpu.eax, 0x7u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x1cu32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { let v: u32 = 0xfffffff9u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  pc = 0x4c8cc8; continue;
 }
 0x4c8cbe => {
  { let v: u32 = cpu.imul2_32(cpu.eax, 0x7u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x1cu32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  pc = 0x4c8cc8; continue;
 }
 0x4c8cc8 => {
  { cpu.sub32(cpu.r32(0x18u32.wrapping_add(cpu.ebp)), 0x5u32); }
  if !cpu.zf { pc = 0x4c8d06; continue; }
  pc = 0x4c8cce; continue;
 }
 0x4c8cce => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x4c8cdc; continue; }
  pc = 0x4c8cd4; continue;
 }
 0x4c8cd4 => {
  { let v: u32 = cpu.r32(0x4ff588u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  pc = 0x4c8ce2; continue;
 }
 0x4c8cdc => {
  { let v: u32 = cpu.r32(0x4ff5bcu32.wrapping_add(cpu.esi)); cpu.esi = v; }
  pc = 0x4c8ce2; continue;
 }
 0x4c8ce2 => {
  { cpu.sub32(cpu.ecx, cpu.esi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4c8d06; continue; }
  pc = 0x4c8ce6; continue;
 }
 0x4c8ce6 => {
  { let v: u32 = cpu.ecx.wrapping_sub(0x7u32); cpu.ecx = v; }
  pc = 0x4c8d06; continue;
 }
 0x4c8ceb => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and8((cpu.ebx as u8), 0x3u8); }
  if !cpu.zf { pc = 0x4c8cfc; continue; }
  pc = 0x4c8cf3; continue;
 }
 0x4c8cf3 => {
  { let v: u32 = cpu.r32(0x4ff584u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.ecx = v; }
  pc = 0x4c8d03; continue;
 }
 0x4c8cfc => {
  { let v: u32 = cpu.r32(0x4ff5b8u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.ecx = v; }
  pc = 0x4c8d03; continue;
 }
 0x4c8d03 => {
  { let v: u32 = cpu.ecx.wrapping_add(cpu.r32(0x20u32.wrapping_add(cpu.ebp))); cpu.ecx = v; }
  pc = 0x4c8d06; continue;
 }
 0x4c8d06 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x1u32); }
  if !cpu.zf { pc = 0x4c8d37; continue; }
  pc = 0x4c8d0c; continue;
 }
 0x4c8d0c => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4ff18cu32, v); }
  { let v: u32 = cpu.imul2_32(cpu.eax, 0x3cu32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x28u32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x4ff188u32, v); }
  { let v: u32 = cpu.imul2_32(cpu.eax, 0x3cu32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x2cu32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, 0x3e8u32); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.r32(0x30u32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4ff190u32, v); }
  pc = 0x4c8d8c; continue;
 }
 0x4c8d37 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4ff19cu32, v); }
  { let v: u32 = cpu.imul2_32(cpu.eax, 0x3cu32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x28u32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, 0x3cu32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x4ff0f8u32)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x2cu32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, 0x3e8u32); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.r32(0x30u32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4ff1a0u32, v); }
  if !cpu.sf { pc = 0x4c8d6f; continue; }
  pc = 0x4c8d62; continue;
 }
 0x4c8d62 => {
  { let v: u32 = cpu.add32(cpu.eax, 0x5265c00u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4ff1a0u32, v); }
  pc = 0x4c8d80; continue;
 }
 0x4c8d6f => {
  { let v: u32 = 0x5265c00u32; cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if (cpu.sf != cpu.of) { pc = 0x4c8d86; continue; }
  pc = 0x4c8d78; continue;
 }
 0x4c8d78 => {
  { let v: u32 = cpu.sub32(cpu.eax, cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4ff1a0u32, v); }
  pc = 0x4c8d80; continue;
 }
 0x4c8d80 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x4ff19cu32, v); }
  pc = 0x4c8d86; continue;
 }
 0x4c8d86 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x4ff198u32, v); }
  pc = 0x4c8d8c; continue;
 }
 0x4c8d8c => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c8d90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c8d90); }
 let mut pc: u32 = 0x4c8d90;
 loop { match pc {
 0x4c8d90 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  cpu.push(0x4c8da0); f_004c5953(cpu);
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  if (cpu.sf == cpu.of) { pc = 0x4c8dad; continue; }
  pc = 0x4c8da6; continue;
 }
 0x4c8da6 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4c8e96; continue;
 }
 0x4c8dad => {
  { cpu.sub32(cpu.r32(0x40u32.wrapping_add(cpu.edi)), 0x0u32); }
  if !cpu.zf { pc = 0x4c8dc7; continue; }
  pc = 0x4c8db3; continue;
 }
 0x4c8db3 => {
  { let v = 0x24u32; cpu.push(v); }
  cpu.push(0x4c8dba); f_004c3a16(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x40u32.wrapping_add(cpu.edi), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x9b3d18u32; cpu.ecx = v; }
  if cpu.zf { pc = 0x4c8dca; continue; }
  pc = 0x4c8dc7; continue;
 }
 0x4c8dc7 => {
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  pc = 0x4c8dca; continue;
 }
 0x4c8dca => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0x7861f80u32; cpu.edi = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.edi; cpu.idiv32(v); }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.imul2_32(cpu.edx, 0xf879e080u32); cpu.edx = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.edx); cpu.esi = v; }
  { let v: u32 = 0x46u32.wrapping_add(cpu.eax.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = 0x1e13380u32; cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x4c8e09; continue; }
  pc = 0x4c8dee; continue;
 }
 0x4c8dee => {
  { let v: u32 = cpu.esi.wrapping_sub(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x4c8e09; continue; }
  pc = 0x4c8df5; continue;
 }
 0x4c8df5 => {
  { let v: u32 = cpu.esi.wrapping_sub(cpu.eax); cpu.esi = v; }
  { let v: u32 = 0x1e28500u32; cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x4c8e06; continue; }
  pc = 0x4c8e01; continue;
 }
 0x4c8e01 => {
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.eax); cpu.esi = v; }
  pc = 0x4c8e09; continue;
 }
 0x4c8e06 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x4c8e09; continue;
 }
 0x4c8e09 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.ecx), v); }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v: u32 = 0x15180u32; cpu.edi = v; }
  { let v = cpu.edi; cpu.idiv32(v); }
  { let v: u32 = 0x4ff588u32; cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.imul2_32(cpu.eax, 0xfffeae80u32); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { pc = 0x4c8e2f; continue; }
  pc = 0x4c8e2a; continue;
 }
 0x4c8e2a => {
  { let v: u32 = 0x4ff5bcu32; cpu.edi = v; }
  pc = 0x4c8e2f; continue;
 }
 0x4c8e2f => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.edi); cpu.ebx = v; }
  pc = 0x4c8e38; continue;
 }
 0x4c8e38 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ebx)), cpu.edx); }
  if (cpu.sf == cpu.of) { pc = 0x4c8e42; continue; }
  pc = 0x4c8e3c; continue;
 }
 0x4c8e3c => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x4u32); cpu.ebx = v; }
  pc = 0x4c8e38; continue;
 }
 0x4c8e42 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.ecx), v); }
  { let v = 0x7u32; cpu.push(v); }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.r32(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(4)))); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x15180u32; cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.edi; cpu.idiv32(v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v = 0x3cu32; cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.edi; cpu.idiv32(v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0xe10u32; cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.ecx), v); }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.edi; cpu.idiv32(v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.imul2_32(cpu.eax, 0xfffff1f0u32); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.edi; cpu.idiv32(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.imul2_32(cpu.eax, 0x3cu32); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.and32(cpu.r32(0x20u32.wrapping_add(cpu.ecx)), 0x0u32); cpu.w32(0x20u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  pc = 0x4c8e96; continue;
 }
 0x4c8e96 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c8e9a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c8e9a); }
 let mut pc: u32 = 0x4c8e9a;
 loop { match pc {
 0x4c8e9a => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x24u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx.wrapping_sub(0x76cu32); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0x46u32); }
  if (cpu.sf != cpu.of) { pc = 0x4c8f56; continue; }
  pc = 0x4c8eb3; continue;
 }
 0x4c8eb3 => {
  { cpu.sub32(cpu.ebx, 0x8au32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4c8f56; continue; }
  pc = 0x4c8ebf; continue;
 }
 0x4c8ebf => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x4ff5b8u32.wrapping_add(cpu.edi.wrapping_mul(4))); cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.esi = v; }
  { cpu.and8((cpu.ebx as u8), 0x3u8); }
  if !cpu.zf { pc = 0x4c8ed9; continue; }
  pc = 0x4c8ed3; continue;
 }
 0x4c8ed3 => {
  { cpu.sub32(cpu.edi, 0x2u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4c8ed9; continue; }
  pc = 0x4c8ed8; continue;
 }
 0x4c8ed8 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x4c8ed9; continue;
 }
 0x4c8ed9 => {
  cpu.push(0x4c8ede); f_004c87ce(cpu);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.ebx); cpu.ecx = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, 0x16du32); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = cpu.imul2_32(cpu.ecx, 0x3cu32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.r32(0x18u32.wrapping_add(cpu.ebp))); cpu.ecx = v; }
  { let v: u32 = cpu.imul2_32(cpu.ecx, 0x3cu32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.r32(0x4ff0f0u32)); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.ebp)), 0x1u32); }
  { let v: u32 = cpu.edi; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = 0x7c558180u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x4c8f4c; continue; }
  pc = 0x4c8f2c; continue;
 }
 0x4c8f2c => {
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.ebp)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x4c8f52; continue; }
  pc = 0x4c8f32; continue;
 }
 0x4c8f32 => {
  { cpu.sub32(cpu.r32(0x4ff0f4u32), 0x0u32); }
  if cpu.zf { pc = 0x4c8f52; continue; }
  pc = 0x4c8f3b; continue;
 }
 0x4c8f3b => {
  { let v: u32 = 0xffffffdcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c8f44); f_004c8a83(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c8f52; continue; }
  pc = 0x4c8f4c; continue;
 }
 0x4c8f4c => {
  { let v: u32 = cpu.add32(cpu.ecx, cpu.r32(0x4ff0f8u32)); cpu.ecx = v; }
  pc = 0x4c8f52; continue;
 }
 0x4c8f52 => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  pc = 0x4c8f59; continue;
 }
 0x4c8f56 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x4c8f59; continue;
 }
 0x4c8f59 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c8f5c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c8f5c); }
 let mut pc: u32 = 0x4c8f5c;
 loop { match pc {
 0x4c8f5c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d6b68u32; cpu.push(v); }
  { let v = 0x4c69c4u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c8fac; continue;
 }
 0x4c8fac => {
  { let v: u32 = cpu.or32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c8f93(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c8f93); }
 let mut pc: u32 = 0x4c8f93;
 loop { match pc {
 0x4c8f93 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.sub32(cpu.eax, 0xc0000005u32); }
  { let v: u8 = (cpu.zf) as u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c8fa7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c8fa7); }
 let mut pc: u32 = 0x4c8fa7;
 loop { match pc {
 0x4c8fa7 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c8fc1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c8fc1); }
 let mut pc: u32 = 0x4c8fc1;
 loop { match pc {
 0x4c8fc1 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.r32(0xd3e8a0u32)); }
  if !cpu.cf { pc = 0x4c900e; continue; }
  pc = 0x4c8fce; continue;
 }
 0x4c8fce => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0xd3e7a0u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4))), 0x1u8); }
  if cpu.zf { pc = 0x4c900e; continue; }
  pc = 0x4c8fe9; continue;
 }
 0x4c8fe9 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c8ff0); f_004cd54d(cpu);
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c8ffe); f_004c9026(cpu);
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  cpu.push(0x4c9006); f_004cd5ac(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c900e => {
  cpu.push(0x4c9013); f_004c3da3(cpu);
  { let v: u32 = 0x9u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x4c901e); f_004c3dac(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) & 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c9026(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c9026); }
 let mut pc: u32 = 0x4c9026;
 loop { match pc {
 0x4c9026 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c9032); f_004cd50b(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4c9045; continue; }
  pc = 0x4c9038; continue;
 }
 0x4c9038 => {
  cpu.push(0x4c903d); f_004c3da3(cpu);
  { let v: u32 = 0x9u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4c9072; continue;
 }
 0x4c9045 => {
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4d5114u32); cpu.push(0x4c9056); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.sub32(cpu.edi, 0xffffffffu32); }
  if !cpu.zf { pc = 0x4c9065; continue; }
  pc = 0x4c905d; continue;
 }
 0x4c905d => {
  let t = cpu.r32(0x4d50acu32); cpu.push(0x4c9063); cpu.call(t);
  pc = 0x4c9067; continue;
 }
 0x4c9065 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x4c9067; continue;
 }
 0x4c9067 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c9077; continue; }
  pc = 0x4c906b; continue;
 }
 0x4c906b => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c9071); f_004c3d30(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c9072; continue;
 }
 0x4c9072 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x4c9096; continue;
 }
 0x4c9077 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.esi & 0x1fu32; cpu.esi = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.r32(0xd3e7a0u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { let v: u8 = cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4))), 0xfdu8); cpu.w8(0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x4c9096; continue;
 }
 0x4c9096 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c9099(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c9099); }
 let mut pc: u32 = 0x4c9099;
 loop { match pc {
 0x4c9099 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x48u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x480u32; cpu.push(v); }
  cpu.push(0x4c90ac); f_004c3a16(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x4c90bb; continue; }
  pc = 0x4c90b3; continue;
 }
 0x4c90b3 => {
  { let v = 0x1bu32; cpu.push(v); }
  cpu.push(0x4c90ba); f_004c4d7b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c90bb; continue;
 }
 0x4c90bb => {
  { let v: u32 = cpu.esi; cpu.w32(0xd3e7a0u32, v); }
  { let v: u32 = 0x20u32; cpu.w32(0xd3e8a0u32, v); }
  { let v: u32 = 0x480u32.wrapping_add(cpu.esi); cpu.eax = v; }
  pc = 0x4c90d1; continue;
 }
 0x4c90d1 => {
  { cpu.sub32(cpu.esi, cpu.eax); }
  if !cpu.cf { pc = 0x4c90f3; continue; }
  pc = 0x4c90d5; continue;
 }
 0x4c90d5 => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.esi)) & 0x0u8; cpu.w8(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) | 0xffffffffu32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)) & 0x0u32; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = 0xau8; cpu.w8(0x5u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xd3e7a0u32); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x24u32); cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x480u32); cpu.eax = v; }
  pc = 0x4c90d1; continue;
 }
 0x4c90f3 => {
  { let v: u32 = 0xffffffb8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4d516cu32); cpu.push(0x4c90fd); cpu.call(t);
  { cpu.sub16(cpu.r16(0xffffffeau32.wrapping_add(cpu.ebp)), 0x0u16); }
  if cpu.zf { pc = 0x4c91d9; continue; }
  pc = 0x4c9108; continue;
 }
 0x4c9108 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c91d9; continue; }
  pc = 0x4c9113; continue;
 }
 0x4c9113 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax); cpu.ebx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edi.wrapping_mul(1)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x800u32; cpu.eax = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x4c9129; continue; }
  pc = 0x4c9127; continue;
 }
 0x4c9127 => {
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x4c9129; continue;
 }
 0x4c9129 => {
  { cpu.sub32(cpu.r32(0xd3e8a0u32), cpu.edi); }
  if (cpu.sf == cpu.of) { pc = 0x4c9187; continue; }
  pc = 0x4c9131; continue;
 }
 0x4c9131 => {
  { let v: u32 = 0xd3e7a4u32; cpu.esi = v; }
  pc = 0x4c9136; continue;
 }
 0x4c9136 => {
  { let v = 0x480u32; cpu.push(v); }
  cpu.push(0x4c9140); f_004c3a16(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x4c9181; continue; }
  pc = 0x4c9145; continue;
 }
 0x4c9145 => {
  { let v: u32 = cpu.r32(0xd3e8a0u32).wrapping_add(0x20u32); cpu.w32(0xd3e8a0u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x480u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  pc = 0x4c9154; continue;
 }
 0x4c9154 => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.cf { pc = 0x4c9174; continue; }
  pc = 0x4c9158; continue;
 }
 0x4c9158 => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.eax)) & 0x0u8; cpu.w8(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) | 0xffffffffu32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)) & 0x0u32; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = 0xau8; cpu.w8(0x5u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x24u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x480u32); cpu.ecx = v; }
  pc = 0x4c9154; continue;
 }
 0x4c9174 => {
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { cpu.sub32(cpu.r32(0xd3e8a0u32), cpu.edi); }
  if (cpu.sf != cpu.of) { pc = 0x4c9136; continue; }
  pc = 0x4c917f; continue;
 }
 0x4c917f => {
  pc = 0x4c9187; continue;
 }
 0x4c9181 => {
  { let v: u32 = cpu.r32(0xd3e8a0u32); cpu.edi = v; }
  pc = 0x4c9187; continue;
 }
 0x4c9187 => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4c91d9; continue; }
  pc = 0x4c918d; continue;
 }
 0x4c918d => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0xffffffffu32); }
  if cpu.zf { pc = 0x4c91cf; continue; }
  pc = 0x4c9197; continue;
 }
 0x4c9197 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), 0x1u8); }
  if cpu.zf { pc = 0x4c91cf; continue; }
  pc = 0x4c919d; continue;
 }
 0x4c919d => {
  { cpu.and8((cpu.eax as u8), 0x8u8); }
  if !cpu.zf { pc = 0x4c91ac; continue; }
  pc = 0x4c91a1; continue;
 }
 0x4c91a1 => {
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x4d5108u32); cpu.push(0x4c91a8); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c91cf; continue; }
  pc = 0x4c91ac; continue;
 }
 0x4c91ac => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0xd3e7a0u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x4c91cf; continue;
 }
 0x4c91cf => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)).wrapping_add(0x4u32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if (cpu.sf != cpu.of) { pc = 0x4c918d; continue; }
  pc = 0x4c91d9; continue;
 }
 0x4c91d9 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x4c91db; continue;
 }
 0x4c91db => {
  { let v: u32 = cpu.r32(0xd3e7a0u32); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.ebx.wrapping_mul(8)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4))), 0xffffffffu32); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.esi = v; }
  if !cpu.zf { pc = 0x4c923a; continue; }
  pc = 0x4c91ed; continue;
 }
 0x4c91ed => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u8 = 0x81u8; cpu.w8(0x4u32.wrapping_add(cpu.esi), v); }
  if !cpu.zf { pc = 0x4c91fa; continue; }
  pc = 0x4c91f5; continue;
 }
 0x4c91f5 => {
  { let v = 0xfffffff6u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x4c9204; continue;
 }
 0x4c91fa => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0xfffffff5u32); cpu.eax = v; }
  pc = 0x4c9204; continue;
 }
 0x4c9204 => {
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4d5118u32); cpu.push(0x4c920b); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.sub32(cpu.edi, 0xffffffffu32); }
  if cpu.zf { pc = 0x4c9229; continue; }
  pc = 0x4c9212; continue;
 }
 0x4c9212 => {
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x4d5108u32); cpu.push(0x4c9219); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c9229; continue; }
  pc = 0x4c921d; continue;
 }
 0x4c921d => {
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x4c922f; continue; }
  pc = 0x4c9229; continue;
 }
 0x4c9229 => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.esi)) | 0x40u8; cpu.w8(0x4u32.wrapping_add(cpu.esi), v); }
  pc = 0x4c923e; continue;
 }
 0x4c922f => {
  { cpu.sub32(cpu.eax, 0x3u32); }
  if !cpu.zf { pc = 0x4c923e; continue; }
  pc = 0x4c9234; continue;
 }
 0x4c9234 => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.esi)) | 0x8u8; cpu.w8(0x4u32.wrapping_add(cpu.esi), v); }
  pc = 0x4c923e; continue;
 }
 0x4c923a => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.esi)) | 0x80u8; cpu.w8(0x4u32.wrapping_add(cpu.esi), v); }
  pc = 0x4c923e; continue;
 }
 0x4c923e => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0x3u32); }
  if (cpu.sf != cpu.of) { pc = 0x4c91db; continue; }
  pc = 0x4c9244; continue;
 }
 0x4c9244 => {
  { let v = cpu.r32(0xd3e8a0u32); cpu.push(v); }
  let t = cpu.r32(0x4d5110u32); cpu.push(0x4c9250); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c9255(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c9255); }
 let mut pc: u32 = 0x4c9255;
 loop { match pc {
 0x4c9255 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esp)), cpu.eax); }
  { let v = 0x1000u32; cpu.push(v); }
  { let v: u8 = (cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4d50b0u32); cpu.push(0x4c926c); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0xd3e780u32, v); }
  if cpu.zf { pc = 0x4c928a; continue; }
  pc = 0x4c9275; continue;
 }
 0x4c9275 => {
  cpu.push(0x4c927a); f_004c9291(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4c928d; continue; }
  pc = 0x4c927e; continue;
 }
 0x4c927e => {
  { let v = cpu.r32(0xd3e780u32); cpu.push(v); }
  let t = cpu.r32(0x4d50b4u32); cpu.push(0x4c928a); cpu.call(t);
  pc = 0x4c928a; continue;
 }
 0x4c928a => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c928d => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c9291(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c9291); }
 let mut pc: u32 = 0x4c9291;
 loop { match pc {
 0x4c9291 => {
  { let v = 0x140u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0xd3e780u32); cpu.push(v); }
  let t = cpu.r32(0x4d50b8u32); cpu.push(0x4c92a4); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0xd3e77cu32, v); }
  if !cpu.zf { pc = 0x4c92ae; continue; }
  pc = 0x4c92ad; continue;
 }
 0x4c92ad => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c92ae => {
  { let v: u32 = cpu.r32(0xd3e774u32) & 0x0u32; cpu.w32(0xd3e774u32, v); }
  { let v: u32 = cpu.and32(cpu.r32(0xd3e778u32), 0x0u32); cpu.w32(0xd3e778u32, v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xd3e770u32, v); }
  { let v: u32 = 0x10u32; cpu.w32(0xd3e768u32, v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c92cf(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c92cf); }
 let mut pc: u32 = 0x4c92cf;
 loop { match pc {
 0x4c92cf => {
  { let v: u32 = cpu.r32(0xd3e778u32); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xd3e77cu32); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.ecx = v; }
  pc = 0x4c92df; continue;
 }
 0x4c92df => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.cf { pc = 0x4c92f7; continue; }
  pc = 0x4c92e3; continue;
 }
 0x4c92e3 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.r32(0xcu32.wrapping_add(cpu.eax))); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0x100000u32); }
  if cpu.cf { pc = 0x4c92f9; continue; }
  pc = 0x4c92f2; continue;
 }
 0x4c92f2 => {
  { let v: u32 = cpu.eax.wrapping_add(0x14u32); cpu.eax = v; }
  pc = 0x4c92df; continue;
 }
 0x4c92f7 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4c92f9; continue;
 }
 0x4c92f9 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c92fa(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c92fa); }
 let mut pc: u32 = 0x4c92fa;
 loop { match pc {
 0x4c92fa => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.r32(0xcu32.wrapping_add(cpu.ecx))); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.edx)); cpu.ebx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0xfffffffcu32); cpu.edx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.shr32(cpu.esi, 15u32); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.imul2_32(cpu.ecx, 0x204u32); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x144u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(1))); cpu.ecx = v; }
  { cpu.and8((cpu.ecx as u8), 0x1u8); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x4c93c0; continue; }
  pc = 0x4c9341; continue;
 }
 0x4c9341 => {
  { let v: u32 = cpu.sar32(cpu.ecx, 4u32); cpu.ecx = v; }
  { let v = 0x3fu32; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.ecx, cpu.edi); }
  if (cpu.cf || cpu.zf) { pc = 0x4c9352; continue; }
  pc = 0x4c934f; continue;
 }
 0x4c934f => {
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c9352; continue;
 }
 0x4c9352 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(1))); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x8u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(1)))); }
  if !cpu.zf { pc = 0x4c93a4; continue; }
  pc = 0x4c935c; continue;
 }
 0x4c935c => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x20u32); }
  if !cpu.cf { pc = 0x4c9380; continue; }
  pc = 0x4c9364; continue;
 }
 0x4c9364 => {
  { let v: u32 = 0x80000000u32; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.edi, (cpu.ecx & 0xff)); cpu.edi = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = !cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))) & cpu.edi; cpu.w32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4)), v); }
  { let v: u8 = cpu.dec8(cpu.r8(0x0u32.wrapping_add(cpu.ecx))); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  if !cpu.zf { pc = 0x4c93a4; continue; }
  pc = 0x4c9379; continue;
 }
 0x4c9379 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) & cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x4c93a4; continue;
 }
 0x4c9380 => {
  { let v: u32 = cpu.ecx.wrapping_add(0xffffffe0u32); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.edi, (cpu.ecx & 0xff)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = !cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.r32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))) & cpu.edi; cpu.w32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4)), v); }
  { let v: u8 = cpu.dec8(cpu.r8(0x0u32.wrapping_add(cpu.ecx))); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  if !cpu.zf { pc = 0x4c93a4; continue; }
  pc = 0x4c939e; continue;
 }
 0x4c939e => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)) & cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x4c93a4; continue;
 }
 0x4c93a4 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(1))); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(1))); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(1))); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(1))); cpu.edi = v; }
  { let v: u32 = cpu.ebx.wrapping_add(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.ebx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c93c0; continue;
 }
 0x4c93c0 => {
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = cpu.sar32(cpu.edi, 4u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.edi, 0x3fu32); }
  if (cpu.cf || cpu.zf) { pc = 0x4c93ce; continue; }
  pc = 0x4c93cb; continue;
 }
 0x4c93cb => {
  { let v = 0x3fu32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x4c93ce; continue;
 }
 0x4c93ce => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x1u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x4c947d; continue; }
  pc = 0x4c93dd; continue;
 }
 0x4c93dd => {
  { let v: u32 = cpu.edx.wrapping_sub(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 4u32); cpu.ecx = v; }
  { let v = 0x3fu32; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  { cpu.sub32(cpu.ecx, cpu.edx); }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  if (cpu.cf || cpu.zf) { pc = 0x4c93f9; continue; }
  pc = 0x4c93f4; continue;
 }
 0x4c93f4 => {
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  pc = 0x4c93f9; continue;
 }
 0x4c93f9 => {
  { let v: u32 = cpu.ebx.wrapping_add(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.sar32(cpu.edi, 4u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.edx); }
  if (cpu.cf || cpu.zf) { pc = 0x4c940b; continue; }
  pc = 0x4c9409; continue;
 }
 0x4c9409 => {
  { let v: u32 = cpu.edx; cpu.edi = v; }
  pc = 0x4c940b; continue;
 }
 0x4c940b => {
  { cpu.sub32(cpu.ecx, cpu.edi); }
  if cpu.zf { pc = 0x4c947a; continue; }
  pc = 0x4c940f; continue;
 }
 0x4c940f => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.r32(0x8u32.wrapping_add(cpu.ecx))); }
  if !cpu.zf { pc = 0x4c9462; continue; }
  pc = 0x4c941a; continue;
 }
 0x4c941a => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x20u32); }
  if !cpu.cf { pc = 0x4c943e; continue; }
  pc = 0x4c9422; continue;
 }
 0x4c9422 => {
  { let v: u32 = 0x80000000u32; cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.edx, (cpu.ecx & 0xff)); cpu.edx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = !cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))) & cpu.edx; cpu.w32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4)), v); }
  { let v: u8 = cpu.dec8(cpu.r8(0x0u32.wrapping_add(cpu.ecx))); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  if !cpu.zf { pc = 0x4c9462; continue; }
  pc = 0x4c9437; continue;
 }
 0x4c9437 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) & cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x4c9462; continue;
 }
 0x4c943e => {
  { let v: u32 = cpu.ecx.wrapping_add(0xffffffe0u32); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.edx, (cpu.ecx & 0xff)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = !cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))) & cpu.edx; cpu.w32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4)), v); }
  { let v: u8 = cpu.dec8(cpu.r8(0x0u32.wrapping_add(cpu.ecx))); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  if !cpu.zf { pc = 0x4c9462; continue; }
  pc = 0x4c945c; continue;
 }
 0x4c945c => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)) & cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x4c9462; continue;
 }
 0x4c9462 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  pc = 0x4c947a; continue;
 }
 0x4c947a => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  pc = 0x4c947d; continue;
 }
 0x4c947d => {
  { cpu.sub32(cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x4c948c; continue; }
  pc = 0x4c9483; continue;
 }
 0x4c9483 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), cpu.edi); }
  if cpu.zf { pc = 0x4c9515; continue; }
  pc = 0x4c948c; continue;
 }
 0x4c948c => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edi.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edi.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x8u32.wrapping_add(cpu.edx))); }
  if !cpu.zf { pc = 0x4c9515; continue; }
  pc = 0x4c94b2; continue;
 }
 0x4c94b2 => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub32(cpu.edi, 0x20u32); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xfu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.inc8((cpu.ecx as u8)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x4u32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  if !cpu.cf { pc = 0x4c94e9; continue; }
  pc = 0x4c94c4; continue;
 }
 0x4c94c4 => {
  { cpu.sub8(cpu.r8(0xfu32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x4c94d8; continue; }
  pc = 0x4c94ca; continue;
 }
 0x4c94ca => {
  { let v: u32 = 0x80000000u32; cpu.ebx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.ebx, (cpu.ecx & 0xff)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x4c94d8; continue;
 }
 0x4c94d8 => {
  { let v: u32 = 0x80000000u32; cpu.ebx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.ebx, (cpu.ecx & 0xff)); cpu.ebx = v; }
  { let v: u32 = 0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), cpu.ebx); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4c9512; continue;
 }
 0x4c94e9 => {
  { cpu.sub8(cpu.r8(0xfu32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x4c94ff; continue; }
  pc = 0x4c94ef; continue;
 }
 0x4c94ef => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.ebx, (cpu.ecx & 0xff)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)) | cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x4c94ff; continue;
 }
 0x4c94ff => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.edi, (cpu.ecx & 0xff)); cpu.edi = v; }
  { let v: u32 = 0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), cpu.edi); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4c9512; continue;
 }
 0x4c9512 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  pc = 0x4c9515; continue;
 }
 0x4c9515 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
  { let v: u32 = cpu.dec32(cpu.r32(0x0u32.wrapping_add(cpu.eax))); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if !cpu.zf { pc = 0x4c9620; continue; }
  pc = 0x4c9526; continue;
 }
 0x4c9526 => {
  { let v: u32 = cpu.r32(0xd3e774u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c9612; continue; }
  pc = 0x4c9533; continue;
 }
 0x4c9533 => {
  { let v: u32 = cpu.r32(0xd3e76cu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4d5104u32); cpu.edi = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 15u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.r32(0xcu32.wrapping_add(cpu.eax))); cpu.ecx = v; }
  { let v: u32 = 0x8000u32; cpu.ebx = v; }
  { let v = 0x4000u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4c9553); cpu.call(t);
  { let v: u32 = cpu.r32(0xd3e76cu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xd3e774u32); cpu.eax = v; }
  { let v: u32 = 0x80000000u32; cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.edx, (cpu.ecx & 0xff)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)) | cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xd3e774u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xd3e76cu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4))) & 0x0u32; cpu.w32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xd3e774u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u8 = cpu.dec8(cpu.r8(0x43u32.wrapping_add(cpu.eax))); cpu.w8(0x43u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xd3e774u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub8(cpu.r8(0x43u32.wrapping_add(cpu.ecx)), 0x0u8); }
  if !cpu.zf { pc = 0x4c95a0; continue; }
  pc = 0x4c9597; continue;
 }
 0x4c9597 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)) & 0xfffffffeu32; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xd3e774u32); cpu.eax = v; }
  pc = 0x4c95a0; continue;
 }
 0x4c95a0 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.eax)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x4c9612; continue; }
  pc = 0x4c95a6; continue;
 }
 0x4c95a6 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.push(v); }
  let t = cpu.edi; cpu.push(0x4c95ae); cpu.call(t);
  { let v: u32 = cpu.r32(0xd3e774u32); cpu.eax = v; }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0xd3e780u32); cpu.push(v); }
  let t = cpu.r32(0x4d50bcu32); cpu.push(0x4c95c4); cpu.call(t);
  { let v: u32 = cpu.r32(0xd3e778u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xd3e77cu32); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xd3e774u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.eax); cpu.ecx = v; }
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4c95ed); f_004c2c00(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xd3e778u32)); cpu.w32(0xd3e778u32, v); }
  { cpu.sub32(cpu.eax, cpu.r32(0xd3e774u32)); }
  if (cpu.cf || cpu.zf) { pc = 0x4c9604; continue; }
  pc = 0x4c9601; continue;
 }
 0x4c9601 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x14u32); cpu.eax = v; }
  pc = 0x4c9604; continue;
 }
 0x4c9604 => {
  { let v: u32 = cpu.r32(0xd3e77cu32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xd3e770u32, v); }
  pc = 0x4c9615; continue;
 }
 0x4c9612 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x4c9615; continue;
 }
 0x4c9615 => {
  { let v: u32 = cpu.eax; cpu.w32(0xd3e774u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xd3e76cu32, v); }
  pc = 0x4c9620; continue;
 }
 0x4c9620 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c9625(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c9625); }
 let mut pc: u32 = 0x4c9625;
 loop { match pc {
 0x4c9625 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xd3e778u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xd3e77cu32); cpu.edx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x17u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0xfffffff0u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.sar32(cpu.ecx, 4u32); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x20u32); }
  if (cpu.sf == cpu.of) { pc = 0x4c9665; continue; }
  pc = 0x4c9657; continue;
 }
 0x4c9657 => {
  { let v: u32 = cpu.esi | 0xffffffffu32; cpu.esi = v; }
  { let v: u32 = cpu.shr32(cpu.esi, (cpu.ecx & 0xff)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c9675; continue;
 }
 0x4c9665 => {
  { let v: u32 = cpu.ecx.wrapping_add(0xffffffe0u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax | 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.shr32(cpu.eax, (cpu.ecx & 0xff)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c9675; continue;
 }
 0x4c9675 => {
  { let v: u32 = cpu.r32(0xd3e770u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.edi); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  if !cpu.cf { pc = 0x4c969c; continue; }
  pc = 0x4c9683; continue;
 }
 0x4c9683 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx & cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edi & cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.or32(cpu.ecx, cpu.edi); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4c969c; continue; }
  pc = 0x4c9691; continue;
 }
 0x4c9691 => {
  { let v: u32 = cpu.ebx.wrapping_add(0x14u32); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  if cpu.cf { pc = 0x4c9683; continue; }
  pc = 0x4c969c; continue;
 }
 0x4c969c => {
  { cpu.sub32(cpu.ebx, cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); }
  if !cpu.zf { pc = 0x4c971a; continue; }
  pc = 0x4c96a1; continue;
 }
 0x4c96a1 => {
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  pc = 0x4c96a3; continue;
 }
 0x4c96a3 => {
  { cpu.sub32(cpu.ebx, cpu.eax); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  if !cpu.cf { pc = 0x4c96bf; continue; }
  pc = 0x4c96aa; continue;
 }
 0x4c96aa => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx & cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edi & cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.or32(cpu.ecx, cpu.edi); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4c96bd; continue; }
  pc = 0x4c96b8; continue;
 }
 0x4c96b8 => {
  { let v: u32 = cpu.ebx.wrapping_add(0x14u32); cpu.ebx = v; }
  pc = 0x4c96a3; continue;
 }
 0x4c96bd => {
  { cpu.sub32(cpu.ebx, cpu.eax); }
  pc = 0x4c96bf; continue;
 }
 0x4c96bf => {
  if !cpu.zf { pc = 0x4c971a; continue; }
  pc = 0x4c96c1; continue;
 }
 0x4c96c1 => {
  { cpu.sub32(cpu.ebx, cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); }
  if !cpu.cf { pc = 0x4c96d7; continue; }
  pc = 0x4c96c6; continue;
 }
 0x4c96c6 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebx)), 0x0u32); }
  if !cpu.zf { pc = 0x4c96d4; continue; }
  pc = 0x4c96cc; continue;
 }
 0x4c96cc => {
  { let v: u32 = cpu.ebx.wrapping_add(0x14u32); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c96c1; continue;
 }
 0x4c96d4 => {
  { cpu.sub32(cpu.ebx, cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); }
  pc = 0x4c96d7; continue;
 }
 0x4c96d7 => {
  if !cpu.zf { pc = 0x4c96ff; continue; }
  pc = 0x4c96d9; continue;
 }
 0x4c96d9 => {
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  pc = 0x4c96db; continue;
 }
 0x4c96db => {
  { cpu.sub32(cpu.ebx, cpu.eax); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  if !cpu.cf { pc = 0x4c96ef; continue; }
  pc = 0x4c96e2; continue;
 }
 0x4c96e2 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebx)), 0x0u32); }
  if !cpu.zf { pc = 0x4c96ed; continue; }
  pc = 0x4c96e8; continue;
 }
 0x4c96e8 => {
  { let v: u32 = cpu.ebx.wrapping_add(0x14u32); cpu.ebx = v; }
  pc = 0x4c96db; continue;
 }
 0x4c96ed => {
  { cpu.sub32(cpu.ebx, cpu.eax); }
  pc = 0x4c96ef; continue;
 }
 0x4c96ef => {
  if !cpu.zf { pc = 0x4c96ff; continue; }
  pc = 0x4c96f1; continue;
 }
 0x4c96f1 => {
  cpu.push(0x4c96f6); f_004c992e(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x4c9713; continue; }
  pc = 0x4c96ff; continue;
 }
 0x4c96ff => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4c9705); f_004c99df(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x4c971a; continue; }
  pc = 0x4c9713; continue;
 }
 0x4c9713 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4c9929; continue;
 }
 0x4c971a => {
  { let v: u32 = cpu.ebx; cpu.w32(0xd3e770u32, v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0xffffffffu32); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x4c9741; continue; }
  pc = 0x4c972d; continue;
 }
 0x4c972d => {
  { let v: u32 = cpu.r32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4))); cpu.edi = v; }
  { let v: u32 = cpu.ecx & cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edi & cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.or32(cpu.ecx, cpu.edi); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4c9778; continue; }
  pc = 0x4c9741; continue;
 }
 0x4c9741 => {
  { let v: u32 = cpu.r32(0xc4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.edx & cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.esi & cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x44u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.or32(cpu.edx, cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  if !cpu.zf { pc = 0x4c9775; continue; }
  pc = 0x4c975e; continue;
 }
 0x4c975e => {
  { let v: u32 = cpu.r32(0x84u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx & cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.edi & cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edi = v; }
  { let v: u32 = cpu.or32(cpu.edx, cpu.edi); cpu.edx = v; }
  if cpu.zf { pc = 0x4c975e; continue; }
  pc = 0x4c9775; continue;
 }
 0x4c9775 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  pc = 0x4c9778; continue;
 }
 0x4c9778 => {
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.imul2_32(cpu.ecx, 0x204u32); cpu.ecx = v; }
  { let v: u32 = 0x144u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, cpu.esi); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4c97a1; continue; }
  pc = 0x4c9794; continue;
 }
 0x4c9794 => {
  { let v: u32 = cpu.r32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4))); cpu.ecx = v; }
  { let v = 0x20u32; cpu.push(v); }
  { let v: u32 = cpu.ecx & cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x4c97a1; continue;
 }
 0x4c97a1 => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x4c97aa; continue; }
  pc = 0x4c97a5; continue;
 }
 0x4c97a5 => {
  { let v: u32 = cpu.shl32(cpu.ecx, 1u32); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x4c97a1; continue;
 }
 0x4c97aa => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edi.wrapping_mul(8))); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp))); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.sar32(cpu.esi, 4u32); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x3fu32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4c97c7; continue; }
  pc = 0x4c97c4; continue;
 }
 0x4c97c4 => {
  { let v = 0x3fu32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x4c97c7; continue;
 }
 0x4c97c7 => {
  { cpu.sub32(cpu.esi, cpu.edi); }
  if cpu.zf { pc = 0x4c98dc; continue; }
  pc = 0x4c97cf; continue;
 }
 0x4c97cf => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x8u32.wrapping_add(cpu.edx))); }
  if !cpu.zf { pc = 0x4c9838; continue; }
  pc = 0x4c97d7; continue;
 }
 0x4c97d7 => {
  { cpu.sub32(cpu.edi, 0x20u32); }
  if (cpu.sf == cpu.of) { pc = 0x4c9807; continue; }
  pc = 0x4c97dc; continue;
 }
 0x4c97dc => {
  { let v: u32 = 0x80000000u32; cpu.ebx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.ebx, (cpu.ecx & 0xff)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.edi.wrapping_mul(1)); cpu.edi = v; }
  { let v: u32 = !cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx & cpu.r32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u8 = cpu.dec8(cpu.r8(0x0u32.wrapping_add(cpu.edi))); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  if !cpu.zf { pc = 0x4c9835; continue; }
  pc = 0x4c97fd; continue;
 }
 0x4c97fd => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)) & cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x4c9838; continue;
 }
 0x4c9807 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.ebx, (cpu.ecx & 0xff)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.edi.wrapping_mul(1)); cpu.edi = v; }
  { let v: u32 = 0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.ecx = v; }
  { let v: u32 = !cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) & cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = cpu.dec8(cpu.r8(0x0u32.wrapping_add(cpu.edi))); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x4c9835; continue; }
  pc = 0x4c982a; continue;
 }
 0x4c982a => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)) & cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  pc = 0x4c9838; continue;
 }
 0x4c9835 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  pc = 0x4c9838; continue;
 }
 0x4c9838 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  if cpu.zf { pc = 0x4c98e8; continue; }
  pc = 0x4c9854; continue;
 }
 0x4c9854 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.esi.wrapping_mul(8))); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.esi.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x8u32.wrapping_add(cpu.edx))); }
  if !cpu.zf { pc = 0x4c98d9; continue; }
  pc = 0x4c9875; continue;
 }
 0x4c9875 => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub32(cpu.esi, 0x20u32); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xbu32.wrapping_add(cpu.ebp), v); }
  if (cpu.sf == cpu.of) { pc = 0x4c98aa; continue; }
  pc = 0x4c9881; continue;
 }
 0x4c9881 => {
  { let v: u8 = cpu.inc8((cpu.ecx as u8)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8(cpu.r8(0xbu32.wrapping_add(cpu.ebp)), 0x0u8); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  if !cpu.zf { pc = 0x4c9898; continue; }
  pc = 0x4c988d; continue;
 }
 0x4c988d => {
  { let v: u32 = 0x80000000u32; cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.edi, (cpu.ecx & 0xff)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)) | cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x4c9898; continue;
 }
 0x4c9898 => {
  { let v: u32 = 0x80000000u32; cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.edi, (cpu.ecx & 0xff)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4))) | cpu.edi; cpu.w32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x4c98d9; continue;
 }
 0x4c98aa => {
  { let v: u8 = cpu.inc8((cpu.ecx as u8)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8(cpu.r8(0xbu32.wrapping_add(cpu.ebp)), 0x0u8); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  if !cpu.zf { pc = 0x4c98c3; continue; }
  pc = 0x4c98b6; continue;
 }
 0x4c98b6 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.edi, (cpu.ecx & 0xff)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)) | cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  pc = 0x4c98c3; continue;
 }
 0x4c98c3 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.esi = v; }
  { let v: u32 = cpu.shr32(cpu.esi, (cpu.ecx & 0xff)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)) | cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x4c98d9; continue;
 }
 0x4c98d9 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  pc = 0x4c98dc; continue;
 }
 0x4c98dc => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x4c98eb; continue; }
  pc = 0x4c98e0; continue;
 }
 0x4c98e0 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
  pc = 0x4c98eb; continue;
 }
 0x4c98e8 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  pc = 0x4c98eb; continue;
 }
 0x4c98eb => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.edx).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  if !cpu.zf { pc = 0x4c9921; continue; }
  pc = 0x4c9907; continue;
 }
 0x4c9907 => {
  { cpu.sub32(cpu.ebx, cpu.r32(0xd3e774u32)); }
  if !cpu.zf { pc = 0x4c9921; continue; }
  pc = 0x4c990f; continue;
 }
 0x4c990f => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0xd3e76cu32)); }
  if !cpu.zf { pc = 0x4c9921; continue; }
  pc = 0x4c991a; continue;
 }
 0x4c991a => {
  { let v: u32 = cpu.and32(cpu.r32(0xd3e774u32), 0x0u32); cpu.w32(0xd3e774u32, v); }
  pc = 0x4c9921; continue;
 }
 0x4c9921 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.edx); cpu.eax = v; }
  pc = 0x4c9929; continue;
 }
 0x4c9929 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c992e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c992e); }
 let mut pc: u32 = 0x4c992e;
 loop { match pc {
 0x4c992e => {
  { let v: u32 = cpu.r32(0xd3e778u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xd3e768u32); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.zf { pc = 0x4c9971; continue; }
  pc = 0x4c9941; continue;
 }
 0x4c9941 => {
  { let v: u32 = 0x50u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xd3e77cu32); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0xd3e780u32); cpu.push(v); }
  let t = cpu.r32(0x4d5160u32); cpu.push(0x4c995c); cpu.call(t);
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x4c99c1; continue; }
  pc = 0x4c9960; continue;
 }
 0x4c9960 => {
  { let v: u32 = cpu.r32(0xd3e768u32).wrapping_add(0x10u32); cpu.w32(0xd3e768u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xd3e77cu32, v); }
  { let v: u32 = cpu.r32(0xd3e778u32); cpu.eax = v; }
  pc = 0x4c9971; continue;
 }
 0x4c9971 => {
  { let v: u32 = cpu.r32(0xd3e77cu32); cpu.ecx = v; }
  { let v = 0x41c4u32; cpu.push(v); }
  { let v = 0x8u32; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v = cpu.r32(0xd3e780u32); cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.esi = v; }
  let t = cpu.r32(0x4d50b8u32); cpu.push(0x4c9990); cpu.call(t);
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  if cpu.zf { pc = 0x4c99c1; continue; }
  pc = 0x4c9997; continue;
 }
 0x4c9997 => {
  { let v = 0x4u32; cpu.push(v); }
  { let v = 0x2000u32; cpu.push(v); }
  { let v = 0x100000u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x4d510cu32); cpu.push(0x4c99aa); cpu.call(t);
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  if !cpu.zf { pc = 0x4c99c5; continue; }
  pc = 0x4c99b1; continue;
 }
 0x4c99b1 => {
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0xd3e780u32); cpu.push(v); }
  let t = cpu.r32(0x4d50bcu32); cpu.push(0x4c99c1); cpu.call(t);
  pc = 0x4c99c1; continue;
 }
 0x4c99c1 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4c99dc; continue;
 }
 0x4c99c5 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)) | 0xffffffffu32; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xd3e778u32)); cpu.w32(0xd3e778u32, v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0xffffffffu32); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x4c99dc; continue;
 }
 0x4c99dc => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c99df(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c99df); }
 let mut pc: u32 = 0x4c99df;
 loop { match pc {
 0x4c99df => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ecx)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x4c99f1; continue;
 }
 0x4c99f1 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x4c99fa; continue; }
  pc = 0x4c99f5; continue;
 }
 0x4c99f5 => {
  { let v: u32 = cpu.shl32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x4c99f1; continue;
 }
 0x4c99fa => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v = 0x3fu32; cpu.push(v); }
  { let v: u32 = cpu.imul2_32(cpu.eax, 0x204u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  { let v: u32 = 0x144u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c9a0f; continue;
 }
 0x4c9a0f => {
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax.wrapping_add(0x8u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  if !cpu.zf { pc = 0x4c9a0f; continue; }
  pc = 0x4c9a1b; continue;
 }
 0x4c9a1b => {
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v = 0x4u32; cpu.push(v); }
  { let v: u32 = cpu.shl32(cpu.edi, 15u32); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.r32(0xcu32.wrapping_add(cpu.ecx))); cpu.edi = v; }
  { let v = 0x1000u32; cpu.push(v); }
  { let v = 0x8000u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x4d510cu32); cpu.push(0x4c9a36); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4c9a42; continue; }
  pc = 0x4c9a3a; continue;
 }
 0x4c9a3a => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x4c9ad5; continue;
 }
 0x4c9a42 => {
  { let v: u32 = 0x7000u32.wrapping_add(cpu.edi); cpu.edx = v; }
  { cpu.sub32(cpu.edi, cpu.edx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x4c9a88; continue; }
  pc = 0x4c9a4c; continue;
 }
 0x4c9a4c => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.edi); cpu.eax = v; }
  pc = 0x4c9a4f; continue;
 }
 0x4c9a4f => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.eax)) | 0xffffffffu32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xfecu32.wrapping_add(cpu.eax)) | 0xffffffffu32; cpu.w32(0xfecu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0xffcu32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = 0xff0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0xffffeffcu32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0xff0u32; cpu.w32(0xfe8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax.wrapping_add(0x1000u32); cpu.eax = v; }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.edx); }
  if (cpu.cf || cpu.zf) { pc = 0x4c9a4f; continue; }
  pc = 0x4c9a88; continue;
 }
 0x4c9a88 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x1f8u32); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.edx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esi).wrapping_add(cpu.ebx.wrapping_mul(4))) & 0x0u32; cpu.w32(0x44u32.wrapping_add(cpu.esi).wrapping_add(cpu.ebx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.edi; cpu.w32(0xc4u32.wrapping_add(cpu.esi).wrapping_add(cpu.ebx.wrapping_mul(4)), v); }
  { let v: u8 = cpu.r8(0x43u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.inc8((cpu.ecx as u8)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x43u32.wrapping_add(cpu.esi), v); }
  if !cpu.zf { pc = 0x4c9ac5; continue; }
  pc = 0x4c9ac2; continue;
 }
 0x4c9ac2 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)) | cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x4c9ac5; continue;
 }
 0x4c9ac5 => {
  { let v: u32 = 0x80000000u32; cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.edx, (cpu.ecx & 0xff)); cpu.edx = v; }
  { let v: u32 = !cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.and32(cpu.r32(0x8u32.wrapping_add(cpu.eax)), cpu.edx); cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  pc = 0x4c9ad5; continue;
 }
 0x4c9ad5 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c9ada(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c9ada); }
 let mut pc: u32 = 0x4c9ada;
 loop { match pc {
 0x4c9ada => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = 0x17u32.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.r32(0xcu32.wrapping_add(cpu.ecx))); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.esi & 0xfffffff0u32; cpu.esi = v; }
  { let v: u32 = cpu.shr32(cpu.edx, 15u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.imul2_32(cpu.ecx, 0x204u32); cpu.ecx = v; }
  { let v: u32 = 0x144u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.esi, cpu.ecx); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.edi.wrapping_mul(1))); cpu.ebx = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.edi.wrapping_mul(1)); cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4c9c88; continue; }
  pc = 0x4c9b29; continue;
 }
 0x4c9b29 => {
  { cpu.and8((cpu.ebx as u8), 0x1u8); }
  if !cpu.zf { pc = 0x4c9c81; continue; }
  pc = 0x4c9b32; continue;
 }
 0x4c9b32 => {
  { let v: u32 = cpu.ebx.wrapping_add(cpu.ecx); cpu.ebx = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4c9c81; continue; }
  pc = 0x4c9b3c; continue;
 }
 0x4c9b3c => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 4u32); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x3fu32); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  if (cpu.cf || cpu.zf) { pc = 0x4c9b51; continue; }
  pc = 0x4c9b4b; continue;
 }
 0x4c9b4b => {
  { let v = 0x3fu32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c9b51; continue;
 }
 0x4c9b51 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.r32(0x8u32.wrapping_add(cpu.edi))); }
  if !cpu.zf { pc = 0x4c9ba1; continue; }
  pc = 0x4c9b59; continue;
 }
 0x4c9b59 => {
  { cpu.sub32(cpu.ecx, 0x20u32); }
  if !cpu.cf { pc = 0x4c9b7d; continue; }
  pc = 0x4c9b5e; continue;
 }
 0x4c9b5e => {
  { let v: u32 = 0x80000000u32; cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.ebx, (cpu.ecx & 0xff)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = !cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4))) & cpu.ebx; cpu.w32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  { let v: u8 = cpu.dec8(cpu.r8(0x0u32.wrapping_add(cpu.ecx))); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  if !cpu.zf { pc = 0x4c9ba1; continue; }
  pc = 0x4c9b76; continue;
 }
 0x4c9b76 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) & cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x4c9ba1; continue;
 }
 0x4c9b7d => {
  { let v: u32 = cpu.ecx.wrapping_add(0xffffffe0u32); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.ebx, (cpu.ecx & 0xff)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = !cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4))) & cpu.ebx; cpu.w32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  { let v: u8 = cpu.dec8(cpu.r8(0x0u32.wrapping_add(cpu.ecx))); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  if !cpu.zf { pc = 0x4c9ba1; continue; }
  pc = 0x4c9b9b; continue;
 }
 0x4c9b9b => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)) & cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x4c9ba1; continue;
 }
 0x4c9ba1 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.esi); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)).wrapping_add(cpu.ecx); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4c9c6f; continue; }
  pc = 0x4c9bc5; continue;
 }
 0x4c9bc5 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.edi, 4u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.ecx = v; }
  { cpu.sub32(cpu.edi, 0x3fu32); }
  if (cpu.cf || cpu.zf) { pc = 0x4c9bdb; continue; }
  pc = 0x4c9bd8; continue;
 }
 0x4c9bd8 => {
  { let v = 0x3fu32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x4c9bdb; continue;
 }
 0x4c9bdb => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edi.wrapping_mul(8)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.r32(0x8u32.wrapping_add(cpu.ecx))); }
  if !cpu.zf { pc = 0x4c9c5d; continue; }
  pc = 0x4c9c01; continue;
 }
 0x4c9c01 => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub32(cpu.edi, 0x20u32); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x13u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.inc8((cpu.ecx as u8)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x4u32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  if !cpu.cf { pc = 0x4c9c34; continue; }
  pc = 0x4c9c13; continue;
 }
 0x4c9c13 => {
  { cpu.sub8(cpu.r8(0x13u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x4c9c27; continue; }
  pc = 0x4c9c19; continue;
 }
 0x4c9c19 => {
  { let v: u32 = 0x80000000u32; cpu.ebx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.ebx, (cpu.ecx & 0xff)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x4c9c27; continue;
 }
 0x4c9c27 => {
  { let v: u32 = 0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0x80000000u32; cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  pc = 0x4c9c59; continue;
 }
 0x4c9c34 => {
  { cpu.sub8(cpu.r8(0x13u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x4c9c4a; continue; }
  pc = 0x4c9c3a; continue;
 }
 0x4c9c3a => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.ebx, (cpu.ecx & 0xff)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)) | cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x4c9c4a; continue;
 }
 0x4c9c4a => {
  { let v: u32 = 0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.edx = v; }
  pc = 0x4c9c59; continue;
 }
 0x4c9c59 => {
  { let v: u32 = cpu.shr32(cpu.edx, (cpu.ecx & 0xff)); cpu.edx = v; }
  { let v: u32 = cpu.or32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4c9c5d; continue;
 }
 0x4c9c5d => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.edx).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  pc = 0x4c9c72; continue;
 }
 0x4c9c6f => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  pc = 0x4c9c72; continue;
 }
 0x4c9c72 => {
  { let v: u32 = 0x1u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.edx).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  pc = 0x4c9dc8; continue;
 }
 0x4c9c81 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4c9dcb; continue;
 }
 0x4c9c88 => {
  if (cpu.sf == cpu.of) { pc = 0x4c9dc8; continue; }
  pc = 0x4c9c8e; continue;
 }
 0x4c9c8e => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)).wrapping_sub(cpu.esi); cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x1u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebx).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.sar32(cpu.esi, 4u32); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebx), v); }
  { cpu.sub32(cpu.esi, 0x3fu32); }
  if (cpu.cf || cpu.zf) { pc = 0x4c9cb3; continue; }
  pc = 0x4c9cb0; continue;
 }
 0x4c9cb0 => {
  { let v = 0x3fu32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x4c9cb3; continue;
 }
 0x4c9cb3 => {
  { cpu.and8(cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x1u8); }
  if !cpu.zf { pc = 0x4c9d42; continue; }
  pc = 0x4c9cbd; continue;
 }
 0x4c9cbd => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.sar32(cpu.esi, 4u32); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x3fu32); }
  if (cpu.cf || cpu.zf) { pc = 0x4c9ccc; continue; }
  pc = 0x4c9cc9; continue;
 }
 0x4c9cc9 => {
  { let v = 0x3fu32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x4c9ccc; continue;
 }
 0x4c9ccc => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x8u32.wrapping_add(cpu.edi))); }
  if !cpu.zf { pc = 0x4c9d1b; continue; }
  pc = 0x4c9cd4; continue;
 }
 0x4c9cd4 => {
  { cpu.sub32(cpu.esi, 0x20u32); }
  if !cpu.cf { pc = 0x4c9cf7; continue; }
  pc = 0x4c9cd9; continue;
 }
 0x4c9cd9 => {
  { let v: u32 = 0x80000000u32; cpu.ebx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.ebx, (cpu.ecx & 0xff)); cpu.ebx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.esi = v; }
  { let v: u32 = !cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4))) & cpu.ebx; cpu.w32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  { let v: u8 = cpu.dec8(cpu.r8(0x0u32.wrapping_add(cpu.esi))); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  if !cpu.zf { pc = 0x4c9d18; continue; }
  pc = 0x4c9cf0; continue;
 }
 0x4c9cf0 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) & cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x4c9d18; continue;
 }
 0x4c9cf7 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.ebx, (cpu.ecx & 0xff)); cpu.ebx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = !cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4))) & cpu.ebx; cpu.w32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  { let v: u8 = cpu.dec8(cpu.r8(0x0u32.wrapping_add(cpu.ecx))); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  if !cpu.zf { pc = 0x4c9d18; continue; }
  pc = 0x4c9d12; continue;
 }
 0x4c9d12 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)) & cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x4c9d18; continue;
 }
 0x4c9d18 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  pc = 0x4c9d1b; continue;
 }
 0x4c9d1b => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.sar32(cpu.esi, 4u32); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x3fu32); }
  if (cpu.cf || cpu.zf) { pc = 0x4c9d42; continue; }
  pc = 0x4c9d3f; continue;
 }
 0x4c9d3f => {
  { let v = 0x3fu32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x4c9d42; continue;
 }
 0x4c9d42 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.esi.wrapping_mul(8))); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.esi.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x8u32.wrapping_add(cpu.ebx))); }
  if !cpu.zf { pc = 0x4c9dbf; continue; }
  pc = 0x4c9d63; continue;
 }
 0x4c9d63 => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub32(cpu.esi, 0x20u32); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xfu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.inc8((cpu.ecx as u8)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  if !cpu.cf { pc = 0x4c9d96; continue; }
  pc = 0x4c9d75; continue;
 }
 0x4c9d75 => {
  { cpu.sub8(cpu.r8(0xfu32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x4c9d89; continue; }
  pc = 0x4c9d7b; continue;
 }
 0x4c9d7b => {
  { let v: u32 = 0x80000000u32; cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.edi, (cpu.ecx & 0xff)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x4c9d89; continue;
 }
 0x4c9d89 => {
  { let v: u32 = 0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0x80000000u32; cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  pc = 0x4c9dbb; continue;
 }
 0x4c9d96 => {
  { cpu.sub8(cpu.r8(0xfu32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x4c9dac; continue; }
  pc = 0x4c9d9c; continue;
 }
 0x4c9d9c => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.edi, (cpu.ecx & 0xff)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)) | cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x4c9dac; continue;
 }
 0x4c9dac => {
  { let v: u32 = 0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.edx = v; }
  pc = 0x4c9dbb; continue;
 }
 0x4c9dbb => {
  { let v: u32 = cpu.shr32(cpu.edx, (cpu.ecx & 0xff)); cpu.edx = v; }
  { let v: u32 = cpu.or32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4c9dbf; continue;
 }
 0x4c9dbf => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(1)), v); }
  pc = 0x4c9dc8; continue;
 }
 0x4c9dc8 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x4c9dcb; continue;
 }
 0x4c9dcb => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c9dd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c9dd0); }
 let mut pc: u32 = 0x4c9dd0;
 loop { match pc {
 0x4c9dd0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.r32(0xd3e8a0u32)); }
  if !cpu.cf { pc = 0x4c9e1d; continue; }
  pc = 0x4c9ddd; continue;
 }
 0x4c9ddd => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0xd3e7a0u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4))), 0x1u8); }
  if cpu.zf { pc = 0x4c9e1d; continue; }
  pc = 0x4c9df8; continue;
 }
 0x4c9df8 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c9dff); f_004cd54d(cpu);
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4c9e0d); f_004c9e35(cpu);
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  cpu.push(0x4c9e15); f_004cd5ac(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4c9e1d => {
  cpu.push(0x4c9e22); f_004c3da3(cpu);
  { let v: u32 = 0x9u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x4c9e2d); f_004c3dac(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) & 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c9e35(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c9e35); }
 let mut pc: u32 = 0x4c9e35;
 loop { match pc {
 0x4c9e35 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x414u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), cpu.edi); }
  { let v: u32 = cpu.edi; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x4c9e55; continue; }
  pc = 0x4c9e4e; continue;
 }
 0x4c9e4e => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4c9fbb; continue;
 }
 0x4c9e55 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 5u32); cpu.eax = v; }
  { let v: u32 = 0xd3e7a0u32.wrapping_add(cpu.eax.wrapping_mul(4)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 2u32); cpu.esi = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))), 0x20u8); }
  if cpu.zf { pc = 0x4c9e85; continue; }
  pc = 0x4c9e77; continue;
 }
 0x4c9e77 => {
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c9e82); f_004c9026(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x4c9e85; continue;
 }
 0x4c9e85 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.eax)), 0x80u8); }
  if cpu.zf { pc = 0x4c9f54; continue; }
  pc = 0x4c9e93; continue;
 }
 0x4c9e93 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), cpu.edi); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  if (cpu.cf || cpu.zf) { pc = 0x4c9f8f; continue; }
  pc = 0x4c9ea5; continue;
 }
 0x4c9ea5 => {
  { let v: u32 = 0xfffffbecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  pc = 0x4c9eab; continue;
 }
 0x4c9eab => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x10u32.wrapping_add(cpu.ebp))); }
  if !cpu.cf { pc = 0x4c9edf; continue; }
  pc = 0x4c9eb6; continue;
 }
 0x4c9eb6 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), 0xau8); }
  if !cpu.zf { pc = 0x4c9eca; continue; }
  pc = 0x4c9ec3; continue;
 }
 0x4c9ec3 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0xdu8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x4c9eca; continue;
 }
 0x4c9eca => {
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = 0xfffffbecu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.edx); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x400u32); }
  if (cpu.sf != cpu.of) { pc = 0x4c9eab; continue; }
  pc = 0x4c9edf; continue;
 }
 0x4c9edf => {
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = 0xfffffbecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffbecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.push(v); }
  let t = cpu.r32(0x4d50f8u32); cpu.push(0x4c9f02); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c9f49; continue; }
  pc = 0x4c9f06; continue;
 }
 0x4c9f06 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)).wrapping_add(cpu.eax); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if (cpu.sf != cpu.of) { pc = 0x4c9f1b; continue; }
  pc = 0x4c9f10; continue;
 }
 0x4c9f10 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x10u32.wrapping_add(cpu.ebp))); }
  if cpu.cf { pc = 0x4c9ea5; continue; }
  pc = 0x4c9f1b; continue;
 }
 0x4c9f1b => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x4c9f1d; continue;
 }
 0x4c9f1d => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if !cpu.zf { pc = 0x4c9fb8; continue; }
  pc = 0x4c9f28; continue;
 }
 0x4c9f28 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), cpu.edi); }
  if cpu.zf { pc = 0x4c9f8f; continue; }
  pc = 0x4c9f2d; continue;
 }
 0x4c9f2d => {
  { let v = 0x5u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), cpu.esi); }
  if !cpu.zf { pc = 0x4c9f81; continue; }
  pc = 0x4c9f35; continue;
 }
 0x4c9f35 => {
  cpu.push(0x4c9f3a); f_004c3da3(cpu);
  { let v: u32 = 0x9u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x4c9f45); f_004c3dac(cpu);
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4c9f8a; continue;
 }
 0x4c9f49 => {
  let t = cpu.r32(0x4d50acu32); cpu.push(0x4c9f4f); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c9f1b; continue;
 }
 0x4c9f54 => {
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(v); }
  let t = cpu.r32(0x4d50f8u32); cpu.push(0x4c9f67); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4c9f76; continue; }
  pc = 0x4c9f6b; continue;
 }
 0x4c9f6b => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c9f1d; continue;
 }
 0x4c9f76 => {
  let t = cpu.r32(0x4d50acu32); cpu.push(0x4c9f7c); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4c9f1d; continue;
 }
 0x4c9f81 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4c9f89); f_004c3d30(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4c9f8a; continue;
 }
 0x4c9f8a => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x4c9fbb; continue;
 }
 0x4c9f8f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))), 0x40u8); }
  if cpu.zf { pc = 0x4c9fa4; continue; }
  pc = 0x4c9f98; continue;
 }
 0x4c9f98 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x1au8); }
  if cpu.zf { pc = 0x4c9e4e; continue; }
  pc = 0x4c9fa4; continue;
 }
 0x4c9fa4 => {
  cpu.push(0x4c9fa9); f_004c3da3(cpu);
  { let v: u32 = 0x1cu32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x4c9fb4); f_004c3dac(cpu);
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4c9f8a; continue;
 }
 0x4c9fb8 => {
  { let v: u32 = cpu.sub32(cpu.eax, cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  pc = 0x4c9fbb; continue;
 }
 0x4c9fbb => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004c9fc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4c9fc0); }
 let mut pc: u32 = 0x4c9fc0;
 loop { match pc {
 0x4c9fc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { cpu.sub32(cpu.edi, cpu.esi); }
  if (cpu.cf || cpu.zf) { pc = 0x4c9fe0; continue; }
  pc = 0x4c9fd8; continue;
 }
 0x4c9fd8 => {
  { cpu.sub32(cpu.edi, cpu.eax); }
  if cpu.cf { pc = 0x4ca158; continue; }
  pc = 0x4c9fe0; continue;
 }
 0x4c9fe0 => {
  { cpu.and32(cpu.edi, 0x3u32); }
  if !cpu.zf { pc = 0x4c9ffc; continue; }
  pc = 0x4c9fe8; continue;
 }
 0x4c9fe8 => {
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx & 0x3u32; cpu.edx = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x4ca01c; continue; }
  pc = 0x4c9ff3; continue;
 }
 0x4c9ff3 => {
  { cpu.movs(4, true); }
  pc = cpu.r32(0x4ca108u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x4c9ffc => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = 0x3u32; cpu.edx = v; }
  { let v: u32 = cpu.sub32(cpu.ecx, 0x4u32); cpu.ecx = v; }
  if cpu.cf { pc = 0x4ca014; continue; }
  pc = 0x4ca008; continue;
 }
 0x4ca008 => {
  { let v: u32 = cpu.eax & 0x3u32; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.eax); cpu.ecx = v; }
  pc = cpu.r32(0x4ca020u32.wrapping_add(cpu.eax.wrapping_mul(4))); continue;
 }
 0x4ca014 => {
  pc = cpu.r32(0x4ca118u32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x4ca01c => {
  pc = cpu.r32(0x4ca09cu32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x4ca030 => {
  { let v: u32 = cpu.edx & cpu.ecx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.esi.wrapping_add(0x3u32); cpu.esi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x3u32); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x4ca01c; continue; }
  pc = 0x4ca050; continue;
 }
 0x4ca050 => {
  { cpu.movs(4, true); }
  pc = cpu.r32(0x4ca108u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x4ca05c => {
  { let v: u32 = cpu.edx & cpu.ecx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x2u32); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x4ca01c; continue; }
  pc = 0x4ca076; continue;
 }
 0x4ca076 => {
  { cpu.movs(4, true); }
  pc = cpu.r32(0x4ca108u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x4ca080 => {
  { let v: u32 = cpu.edx & cpu.ecx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x4ca01c; continue; }
  pc = 0x4ca090; continue;
 }
 0x4ca090 => {
  { cpu.movs(4, true); }
  pc = cpu.r32(0x4ca108u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x4ca0bc => {
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe4u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x4ca0c4; continue;
 }
 0x4ca0c4 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x4ca0cc; continue;
 }
 0x4ca0cc => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x4ca0d4; continue;
 }
 0x4ca0d4 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x4ca0dc; continue;
 }
 0x4ca0dc => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x4ca0e4; continue;
 }
 0x4ca0e4 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x4ca0ec; continue;
 }
 0x4ca0ec => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.edi, cpu.eax); cpu.edi = v; }
  pc = 0x4ca0ff; continue;
 }
 0x4ca0ff => {
  pc = cpu.r32(0x4ca108u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x4ca118 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4ca120 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4ca12c => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4ca140 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4ca158 => {
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.esi = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.edi.wrapping_mul(1)); cpu.edi = v; }
  { cpu.and32(cpu.edi, 0x3u32); }
  if !cpu.zf { pc = 0x4ca18c; continue; }
  pc = 0x4ca168; continue;
 }
 0x4ca168 => {
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx & 0x3u32; cpu.edx = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x4ca180; continue; }
  pc = 0x4ca173; continue;
 }
 0x4ca173 => {
  { cpu.df = true; }
  { cpu.movs(4, true); }
  { cpu.df = false; }
  pc = cpu.r32(0x4ca2a0u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x4ca180 => {
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  pc = cpu.r32(0x4ca250u32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x4ca18c => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = 0x3u32; cpu.edx = v; }
  { cpu.sub32(cpu.ecx, 0x4u32); }
  if cpu.cf { pc = 0x4ca1a4; continue; }
  pc = 0x4ca198; continue;
 }
 0x4ca198 => {
  { let v: u32 = cpu.eax & 0x3u32; cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.ecx, cpu.eax); cpu.ecx = v; }
  pc = cpu.r32(0x4ca1a8u32.wrapping_add(cpu.eax.wrapping_mul(4))); continue;
 }
 0x4ca1a4 => {
  pc = cpu.r32(0x4ca2a0u32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x4ca1b8 => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & cpu.ecx; cpu.edx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x4ca180; continue; }
  pc = 0x4ca1ca; continue;
 }
 0x4ca1ca => {
  { cpu.df = true; }
  { cpu.movs(4, true); }
  { cpu.df = false; }
  pc = cpu.r32(0x4ca2a0u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x4ca1d8 => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & cpu.ecx; cpu.edx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.esi.wrapping_sub(0x2u32); cpu.esi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(0x2u32); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x4ca180; continue; }
  pc = 0x4ca1f4; continue;
 }
 0x4ca1f4 => {
  { cpu.df = true; }
  { cpu.movs(4, true); }
  { cpu.df = false; }
  pc = cpu.r32(0x4ca2a0u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x4ca200 => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & cpu.ecx; cpu.edx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.esi.wrapping_sub(0x3u32); cpu.esi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(0x3u32); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x4ca180; continue; }
  pc = 0x4ca226; continue;
 }
 0x4ca226 => {
  { cpu.df = true; }
  { cpu.movs(4, true); }
  { cpu.df = false; }
  pc = cpu.r32(0x4ca2a0u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x4ca254 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x4ca25c; continue;
 }
 0x4ca25c => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x4ca264; continue;
 }
 0x4ca264 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x4ca26c; continue;
 }
 0x4ca26c => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x4ca274; continue;
 }
 0x4ca274 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x4ca27c; continue;
 }
 0x4ca27c => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x4ca284; continue;
 }
 0x4ca284 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.edi, cpu.eax); cpu.edi = v; }
  pc = 0x4ca297; continue;
 }
 0x4ca297 => {
  pc = cpu.r32(0x4ca2a0u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x4ca2b0 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4ca2b8 => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4ca2c8 => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4ca2dc => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004ca2f5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4ca2f5); }
 let mut pc: u32 = 0x4ca2f5;
 loop { match pc {
 0x4ca2f5 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and8((cpu.eax as u8), 0x83u8); }
  if cpu.zf { pc = 0x4ca3cc; continue; }
  pc = 0x4ca305; continue;
 }
 0x4ca305 => {
  { cpu.and8((cpu.eax as u8), 0x40u8); }
  if !cpu.zf { pc = 0x4ca3cc; continue; }
  pc = 0x4ca30d; continue;
 }
 0x4ca30d => {
  { cpu.and8((cpu.eax as u8), 0x2u8); }
  if cpu.zf { pc = 0x4ca31b; continue; }
  pc = 0x4ca311; continue;
 }
 0x4ca311 => {
  { let v: u8 = (cpu.eax as u8) | 0x20u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x4ca3cc; continue;
 }
 0x4ca31b => {
  { let v: u8 = (cpu.eax as u8) | 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and16((cpu.eax as u16), 0x10cu16); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  if !cpu.zf { pc = 0x4ca32f; continue; }
  pc = 0x4ca326; continue;
 }
 0x4ca326 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4ca32c); f_004cbf1d(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4ca334; continue;
 }
 0x4ca32f => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x4ca334; continue;
 }
 0x4ca334 => {
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x4ca342); f_004ca3d1(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4ca3bb; continue; }
  pc = 0x4ca34c; continue;
 }
 0x4ca34c => {
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x4ca3bb; continue; }
  pc = 0x4ca351; continue;
 }
 0x4ca351 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { cpu.and8((cpu.edx as u8), 0x82u8); }
  if !cpu.zf { pc = 0x4ca390; continue; }
  pc = 0x4ca359; continue;
 }
 0x4ca359 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.sub32(cpu.ecx, 0xffffffffu32); }
  if cpu.zf { pc = 0x4ca379; continue; }
  pc = 0x4ca362; continue;
 }
 0x4ca362 => {
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.sar32(cpu.edi, 5u32); cpu.edi = v; }
  { let v: u32 = cpu.ecx & 0x1fu32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xd3e7a0u32.wrapping_add(cpu.edi.wrapping_mul(4))); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edi = v; }
  pc = 0x4ca37e; continue;
 }
 0x4ca379 => {
  { let v: u32 = 0x4ff1a8u32; cpu.edi = v; }
  pc = 0x4ca37e; continue;
 }
 0x4ca37e => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u8 = (cpu.ecx as u8) & 0x82u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), 0x82u8); }
  if !cpu.zf { pc = 0x4ca390; continue; }
  pc = 0x4ca38a; continue;
 }
 0x4ca38a => {
  { let v: u8 = ((cpu.edx >> 8) as u8) | 0x20u8; cpu.edx = (cpu.edx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x4ca390; continue;
 }
 0x4ca390 => {
  { cpu.sub32(cpu.r32(0x18u32.wrapping_add(cpu.esi)), 0x200u32); }
  if !cpu.zf { pc = 0x4ca3ad; continue; }
  pc = 0x4ca399; continue;
 }
 0x4ca399 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.and8((cpu.ecx as u8), 0x8u8); }
  if cpu.zf { pc = 0x4ca3ad; continue; }
  pc = 0x4ca3a1; continue;
 }
 0x4ca3a1 => {
  { cpu.and8(((cpu.ecx >> 8) as u8), 0x4u8); }
  if !cpu.zf { pc = 0x4ca3ad; continue; }
  pc = 0x4ca3a6; continue;
 }
 0x4ca3a6 => {
  { let v: u32 = 0x1000u32; cpu.w32(0x18u32.wrapping_add(cpu.esi), v); }
  pc = 0x4ca3ad; continue;
 }
 0x4ca3ad => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4ca3bb => {
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x10u32; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x10u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)) | cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)) & 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  pc = 0x4ca3cc; continue;
 }
 0x4ca3cc => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004ca3d1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4ca3d1); }
 let mut pc: u32 = 0x4ca3d1;
 loop { match pc {
 0x4ca3d1 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.r32(0xd3e8a0u32)); }
  if !cpu.cf { pc = 0x4ca41e; continue; }
  pc = 0x4ca3de; continue;
 }
 0x4ca3de => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0xd3e7a0u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4))), 0x1u8); }
  if cpu.zf { pc = 0x4ca41e; continue; }
  pc = 0x4ca3f9; continue;
 }
 0x4ca3f9 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4ca400); f_004cd54d(cpu);
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4ca40e); f_004ca436(cpu);
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  cpu.push(0x4ca416); f_004cd5ac(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4ca41e => {
  cpu.push(0x4ca423); f_004c3da3(cpu);
  { let v: u32 = 0x9u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x4ca42e); f_004c3dac(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) & 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004ca436(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4ca436); }
 let mut pc: u32 = 0x4ca436;
 loop { match pc {
 0x4ca436 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  if cpu.zf { pc = 0x4ca608; continue; }
  pc = 0x4ca452; continue;
 }
 0x4ca452 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xd3e7a0u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = 0xd3e7a0u32.wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 2u32); cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), 0x2u8); }
  if !cpu.zf { pc = 0x4ca608; continue; }
  pc = 0x4ca47f; continue;
 }
 0x4ca47f => {
  { cpu.and8((cpu.ecx as u8), 0x48u8); }
  if cpu.zf { pc = 0x4ca4a1; continue; }
  pc = 0x4ca484; continue;
 }
 0x4ca484 => {
  { let v: u8 = cpu.r8(0x5u32.wrapping_add(cpu.eax)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0xau8); }
  if cpu.zf { pc = 0x4ca4a1; continue; }
  pc = 0x4ca48b; continue;
 }
 0x4ca48b => {
  { let v: u32 = cpu.dec32(cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0xau8; cpu.w8(0x5u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  pc = 0x4ca4a1; continue;
 }
 0x4ca4a1 => {
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.push(v); }
  let t = cpu.r32(0x4d513cu32); cpu.push(0x4ca4b6); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4ca4f3; continue; }
  pc = 0x4ca4ba; continue;
 }
 0x4ca4ba => {
  let t = cpu.r32(0x4d50acu32); cpu.push(0x4ca4c0); cpu.call(t);
  { let v = 0x5u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if !cpu.zf { pc = 0x4ca4db; continue; }
  pc = 0x4ca4c7; continue;
 }
 0x4ca4c7 => {
  cpu.push(0x4ca4cc); f_004c3da3(cpu);
  { let v: u32 = 0x9u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x4ca4d7); f_004c3dac(cpu);
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4ca4eb; continue;
 }
 0x4ca4db => {
  { cpu.sub32(cpu.eax, 0x6du32); }
  if cpu.zf { pc = 0x4ca608; continue; }
  pc = 0x4ca4e4; continue;
 }
 0x4ca4e4 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4ca4ea); f_004c3d30(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4ca4eb; continue;
 }
 0x4ca4eb => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x4ca60a; continue;
 }
 0x4ca4f3 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)).wrapping_add(cpu.edx); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), 0x80u8); }
  if cpu.zf { pc = 0x4ca603; continue; }
  pc = 0x4ca50b; continue;
 }
 0x4ca50b => {
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x4ca518; continue; }
  pc = 0x4ca50f; continue;
 }
 0x4ca50f => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ebx)), 0xau8); }
  if !cpu.zf { pc = 0x4ca518; continue; }
  pc = 0x4ca514; continue;
 }
 0x4ca514 => {
  { let v: u8 = (cpu.eax as u8) | 0x4u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x4ca51a; continue;
 }
 0x4ca518 => {
  { let v: u8 = (cpu.eax as u8) & 0xfbu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x4ca51a; continue;
 }
 0x4ca51a => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  if !cpu.cf { pc = 0x4ca5fd; continue; }
  pc = 0x4ca532; continue;
 }
 0x4ca532 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0x1au8); }
  if cpu.zf { pc = 0x4ca5ed; continue; }
  pc = 0x4ca53f; continue;
 }
 0x4ca53f => {
  { cpu.sub8((cpu.eax as u8), 0xdu8); }
  if cpu.zf { pc = 0x4ca54e; continue; }
  pc = 0x4ca543; continue;
 }
 0x4ca543 => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4ca5df; continue;
 }
 0x4ca54e => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if !cpu.cf { pc = 0x4ca56c; continue; }
  pc = 0x4ca554; continue;
 }
 0x4ca554 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0xau8); }
  if !cpu.zf { pc = 0x4ca563; continue; }
  pc = 0x4ca55d; continue;
 }
 0x4ca55d => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)).wrapping_add(0x2u32); cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4ca5c1; continue;
 }
 0x4ca563 => {
  { let v: u8 = 0xdu8; cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4ca5df; continue;
 }
 0x4ca56c => {
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.push(v); }
  let t = cpu.r32(0x4d513cu32); cpu.push(0x4ca586); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4ca594; continue; }
  pc = 0x4ca58a; continue;
 }
 0x4ca58a => {
  let t = cpu.r32(0x4d50acu32); cpu.push(0x4ca590); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4ca5db; continue; }
  pc = 0x4ca594; continue;
 }
 0x4ca594 => {
  { cpu.sub32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x4ca5db; continue; }
  pc = 0x4ca59a; continue;
 }
 0x4ca59a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))), 0x48u8); }
  if cpu.zf { pc = 0x4ca5b6; continue; }
  pc = 0x4ca5a3; continue;
 }
 0x4ca5a3 => {
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0xau8); }
  if cpu.zf { pc = 0x4ca5c1; continue; }
  pc = 0x4ca5aa; continue;
 }
 0x4ca5aa => {
  { let v: u8 = 0xdu8; cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x5u32.wrapping_add(cpu.ecx).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  pc = 0x4ca5df; continue;
 }
 0x4ca5b6 => {
  { cpu.sub32(cpu.ebx, cpu.r32(0xcu32.wrapping_add(cpu.ebp))); }
  if !cpu.zf { pc = 0x4ca5c6; continue; }
  pc = 0x4ca5bb; continue;
 }
 0x4ca5bb => {
  { cpu.sub8(cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)), 0xau8); }
  if !cpu.zf { pc = 0x4ca5c6; continue; }
  pc = 0x4ca5c1; continue;
 }
 0x4ca5c1 => {
  { let v: u8 = 0xau8; cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x4ca5de; continue;
 }
 0x4ca5c6 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4ca5d2); f_004c9026(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub8(cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)), 0xau8); }
  if cpu.zf { pc = 0x4ca5df; continue; }
  pc = 0x4ca5db; continue;
 }
 0x4ca5db => {
  { let v: u8 = 0xdu8; cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x4ca5de; continue;
 }
 0x4ca5de => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x4ca5df; continue;
 }
 0x4ca5df => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if cpu.cf { pc = 0x4ca532; continue; }
  pc = 0x4ca5eb; continue;
 }
 0x4ca5eb => {
  pc = 0x4ca5fd; continue;
 }
 0x4ca5ed => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.esi = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), 0x40u8); }
  if !cpu.zf { pc = 0x4ca5fd; continue; }
  pc = 0x4ca5f9; continue;
 }
 0x4ca5f9 => {
  { let v: u8 = (cpu.eax as u8) | 0x2u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x4ca5fd; continue;
 }
 0x4ca5fd => {
  { let v: u32 = cpu.sub32(cpu.ebx, cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4ca603; continue;
 }
 0x4ca603 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x4ca60a; continue;
 }
 0x4ca608 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4ca60a; continue;
 }
 0x4ca60a => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004ca60f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4ca60f); }
 let mut pc: u32 = 0x4ca60f;
 loop { match pc {
 0x4ca60f => {
  { let v: u32 = cpu.r32(0x9b3d40u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4ca627; continue; }
  pc = 0x4ca618; continue;
 }
 0x4ca618 => {
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.push(v); }
  let t = cpu.eax; cpu.push(0x4ca61e); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x4ca627; continue; }
  pc = 0x4ca623; continue;
 }
 0x4ca623 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4ca627 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004ca62a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4ca62a); }
 let mut pc: u32 = 0x4ca62a;
 loop { match pc {
 0x4ca62a => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.r32(0xd3e8a0u32)); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.cf { pc = 0x4ca6ab; continue; }
  pc = 0x4ca639; continue;
 }
 0x4ca639 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 5u32); cpu.eax = v; }
  { let v: u32 = 0xd3e7a0u32.wrapping_add(cpu.eax.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 2u32); cpu.esi = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))), 0x1u8); }
  if cpu.zf { pc = 0x4ca6ab; continue; }
  pc = 0x4ca659; continue;
 }
 0x4ca659 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4ca65f); f_004cd54d(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))), 0x1u8); }
  if cpu.zf { pc = 0x4ca692; continue; }
  pc = 0x4ca669; continue;
 }
 0x4ca669 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4ca66f); f_004cd50b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4d5080u32); cpu.push(0x4ca677); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4ca685; continue; }
  pc = 0x4ca67b; continue;
 }
 0x4ca67b => {
  let t = cpu.r32(0x4d50acu32); cpu.push(0x4ca681); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x4ca687; continue;
 }
 0x4ca685 => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x4ca687; continue;
 }
 0x4ca687 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x4ca6a0; continue; }
  pc = 0x4ca68b; continue;
 }
 0x4ca68b => {
  cpu.push(0x4ca690); f_004c3dac(cpu);
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4ca692; continue;
 }
 0x4ca692 => {
  cpu.push(0x4ca697); f_004c3da3(cpu);
  { let v: u32 = 0x9u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.or32(cpu.esi, 0xffffffffu32); cpu.esi = v; }
  pc = 0x4ca6a0; continue;
 }
 0x4ca6a0 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4ca6a6); f_004cd5ac(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x4ca6b9; continue;
 }
 0x4ca6ab => {
  cpu.push(0x4ca6b0); f_004c3da3(cpu);
  { let v: u32 = 0x9u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x4ca6b9; continue;
 }
 0x4ca6b9 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004ca6c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4ca6c0); }
 let mut pc: u32 = 0x4ca6c0;
 loop { match pc {
 0x4ca6c0 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  pc = 0x4ca731; continue;
 }
 0x4ca731 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, 0x3u32); }
  if cpu.zf { pc = 0x4ca756; continue; }
  pc = 0x4ca73d; continue;
 }
 0x4ca73d => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x4ca7a8; continue; }
  pc = 0x4ca744; continue;
 }
 0x4ca744 => {
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.and32(cpu.ecx, 0x3u32); }
  if !cpu.zf { pc = 0x4ca73d; continue; }
  pc = 0x4ca74f; continue;
 }
 0x4ca74f => {
  pc = 0x4ca756; continue;
 }
 0x4ca751 => {
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  pc = 0x4ca756; continue;
 }
 0x4ca756 => {
  { let v: u32 = 0x7efefeffu32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax ^ cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { cpu.and32(cpu.eax, 0x81010100u32); }
  if cpu.zf { pc = 0x4ca751; continue; }
  pc = 0x4ca770; continue;
 }
 0x4ca770 => {
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x4ca7a8; continue; }
  pc = 0x4ca774; continue;
 }
 0x4ca774 => {
  { cpu.and8(((cpu.edx >> 8) as u8), ((cpu.edx >> 8) as u8)); }
  if cpu.zf { pc = 0x4ca79f; continue; }
  pc = 0x4ca778; continue;
 }
 0x4ca778 => {
  { cpu.and32(cpu.edx, 0xff0000u32); }
  if cpu.zf { pc = 0x4ca792; continue; }
  pc = 0x4ca780; continue;
 }
 0x4ca780 => {
  { cpu.and32(cpu.edx, 0xff000000u32); }
  if cpu.zf { pc = 0x4ca78a; continue; }
  pc = 0x4ca788; continue;
 }
 0x4ca788 => {
  pc = 0x4ca751; continue;
 }
 0x4ca78a => {
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4ca792 => {
  { let v: u16 = (cpu.edx as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4ca79f => {
  { let v: u16 = (cpu.edx as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4ca7a8 => {
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004ca6d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4ca6d0); }
 let mut pc: u32 = 0x4ca6d0;
 loop { match pc {
 0x4ca6d0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.and32(cpu.ecx, 0x3u32); }
  if cpu.zf { pc = 0x4ca6ec; continue; }
  pc = 0x4ca6dd; continue;
 }
 0x4ca6dd => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x4ca71f; continue; }
  pc = 0x4ca6e4; continue;
 }
 0x4ca6e4 => {
  { cpu.and32(cpu.ecx, 0x3u32); }
  if !cpu.zf { pc = 0x4ca6dd; continue; }
  pc = 0x4ca6ec; continue;
 }
 0x4ca6ec => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = 0x7efefeffu32; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax ^ cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { cpu.and32(cpu.eax, 0x81010100u32); }
  if cpu.zf { pc = 0x4ca6ec; continue; }
  pc = 0x4ca704; continue;
 }
 0x4ca704 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x4ca72e; continue; }
  pc = 0x4ca70b; continue;
 }
 0x4ca70b => {
  { cpu.and8(((cpu.eax >> 8) as u8), ((cpu.eax >> 8) as u8)); }
  if cpu.zf { pc = 0x4ca729; continue; }
  pc = 0x4ca70f; continue;
 }
 0x4ca70f => {
  { cpu.and32(cpu.eax, 0xff0000u32); }
  if cpu.zf { pc = 0x4ca724; continue; }
  pc = 0x4ca716; continue;
 }
 0x4ca716 => {
  { cpu.and32(cpu.eax, 0xff000000u32); }
  if cpu.zf { pc = 0x4ca71f; continue; }
  pc = 0x4ca71d; continue;
 }
 0x4ca71d => {
  pc = 0x4ca6ec; continue;
 }
 0x4ca71f => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.ecx); cpu.edi = v; }
  pc = 0x4ca731; continue;
 }
 0x4ca724 => {
  { let v: u32 = 0xfffffffeu32.wrapping_add(cpu.ecx); cpu.edi = v; }
  pc = 0x4ca731; continue;
 }
 0x4ca729 => {
  { let v: u32 = 0xfffffffdu32.wrapping_add(cpu.ecx); cpu.edi = v; }
  pc = 0x4ca731; continue;
 }
 0x4ca72e => {
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ecx); cpu.edi = v; }
  pc = 0x4ca731; continue;
 }
 0x4ca731 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, 0x3u32); }
  if cpu.zf { pc = 0x4ca756; continue; }
  pc = 0x4ca73d; continue;
 }
 0x4ca73d => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x4ca7a8; continue; }
  pc = 0x4ca744; continue;
 }
 0x4ca744 => {
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.and32(cpu.ecx, 0x3u32); }
  if !cpu.zf { pc = 0x4ca73d; continue; }
  pc = 0x4ca74f; continue;
 }
 0x4ca74f => {
  pc = 0x4ca756; continue;
 }
 0x4ca751 => {
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  pc = 0x4ca756; continue;
 }
 0x4ca756 => {
  { let v: u32 = 0x7efefeffu32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax ^ cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { cpu.and32(cpu.eax, 0x81010100u32); }
  if cpu.zf { pc = 0x4ca751; continue; }
  pc = 0x4ca770; continue;
 }
 0x4ca770 => {
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x4ca7a8; continue; }
  pc = 0x4ca774; continue;
 }
 0x4ca774 => {
  { cpu.and8(((cpu.edx >> 8) as u8), ((cpu.edx >> 8) as u8)); }
  if cpu.zf { pc = 0x4ca79f; continue; }
  pc = 0x4ca778; continue;
 }
 0x4ca778 => {
  { cpu.and32(cpu.edx, 0xff0000u32); }
  if cpu.zf { pc = 0x4ca792; continue; }
  pc = 0x4ca780; continue;
 }
 0x4ca780 => {
  { cpu.and32(cpu.edx, 0xff000000u32); }
  if cpu.zf { pc = 0x4ca78a; continue; }
  pc = 0x4ca788; continue;
 }
 0x4ca788 => {
  pc = 0x4ca751; continue;
 }
 0x4ca78a => {
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4ca792 => {
  { let v: u16 = (cpu.edx as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4ca79f => {
  { let v: u16 = (cpu.edx as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4ca7a8 => {
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004ca7b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4ca7b0); }
 let mut pc: u32 = 0x4ca7b0;
 loop { match pc {
 0x4ca7b0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0xffu32); }
  if (cpu.cf || cpu.zf) { pc = 0x4ca811; continue; }
  pc = 0x4ca7c0; continue;
 }
 0x4ca7c0 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0xbu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.shr32(cpu.eax, 8u32); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xau32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = (cpu.eax as u8) as u32; cpu.eax = v; }
  { cpu.and8(cpu.r8(0xd3e661u32.wrapping_add(cpu.eax)), 0x4u8); }
  if cpu.zf { pc = 0x4ca826; continue; }
  pc = 0x4ca7d7; continue;
 }
 0x4ca7d7 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.r32(0xd3e54cu32); cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xau32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x200u32; cpu.push(v); }
  { let v = cpu.r32(0xd3e764u32); cpu.push(v); }
  cpu.push(0x4ca7fb); f_004c7fa3(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x20u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4ca826; continue; }
  pc = 0x4ca802; continue;
 }
 0x4ca802 => {
  { let v: u32 = cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)) as u32; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 8u32); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.ecx); cpu.eax = v; }
  pc = 0x4ca828; continue;
 }
 0x4ca811 => {
  { let v: u8 = cpu.r8(0xd3e661u32.wrapping_add(cpu.ebx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8) & 0x20u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0x20u8); }
  if !cpu.zf { pc = 0x4ca826; continue; }
  pc = 0x4ca81d; continue;
 }
 0x4ca81d => {
  { let v: u32 = cpu.r8(0xd3e560u32.wrapping_add(cpu.ebx)) as u32; cpu.eax = v; }
  pc = 0x4ca828; continue;
 }
 0x4ca826 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  pc = 0x4ca828; continue;
 }
 0x4ca828 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004caa00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4caa00); }
 let mut pc: u32 = 0x4caa00;
 loop { match pc {
 0x4caa00 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xffffffe0u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4caa20; continue;
 }
 0x4caa20 => {
  { let v = cpu.st(0); cpu.wf64(0xfffffff8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x4caa40); f_004cd89d(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = cpu.rf64(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { cpu.sub16(cpu.r16(0x8u32.wrapping_add(cpu.ebp)), 0x27fu16); }
  if cpu.zf { pc = 0x4caa51; continue; }
  pc = 0x4caa4e; continue;
 }
 0x4caa4e => {
  { cpu.fpu_control = cpu.r16(0x8u32.wrapping_add(cpu.ebp)); }
  pc = 0x4caa51; continue;
 }
 0x4caa51 => {
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004caa17(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4caa17); }
 let mut pc: u32 = 0x4caa17;
 loop { match pc {
 0x4caa17 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xffffffe0u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.st(0); cpu.wf64(0xfffffff8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x4caa40); f_004cd89d(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = cpu.rf64(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { cpu.sub16(cpu.r16(0x8u32.wrapping_add(cpu.ebp)), 0x27fu16); }
  if cpu.zf { pc = 0x4caa51; continue; }
  pc = 0x4caa4e; continue;
 }
 0x4caa4e => {
  { cpu.fpu_control = cpu.r16(0x8u32.wrapping_add(cpu.ebp)); }
  pc = 0x4caa51; continue;
 }
 0x4caa51 => {
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004caa60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4caa60); }
 let mut pc: u32 = 0x4caa60;
 loop { match pc {
 0x4caa60 => {
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.round(cpu.st(0)); cpu.set_st(0, v); }
  { let v = cpu.st(0) - cpu.st(1); cpu.set_st(1, v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v = 2f64.powf(cpu.st(0)) - 1.0; cpu.set_st(0, v); }
  { cpu.fpush(1.0); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { cpu.fscale(); }
  { let v = cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004caa75(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4caa75); }
 let mut pc: u32 = 0x4caa75;
 loop { match pc {
 0x4caa75 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx & 0x300u32; cpu.edx = v; }
  { let v: u32 = cpu.or32(cpu.edx, 0x7fu32); cpu.edx = v; }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0x6u32.wrapping_add(cpu.esp), v); }
  { cpu.fpu_control = cpu.r16(0x6u32.wrapping_add(cpu.esp)); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004caa8c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4caa8c); }
 let mut pc: u32 = 0x4caa8c;
 loop { match pc {
 0x4caa8c => {
  { cpu.and32(cpu.eax, 0x80000u32); }
  if cpu.zf { pc = 0x4caa99; continue; }
  pc = 0x4caa93; continue;
 }
 0x4caa93 => {
  { let v: u32 = 0x7u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4caa99 => {
  { let v = cpu.st(0) + cpu.rf64(0x4d6eb0u32); cpu.set_st(0, v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004caaa5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4caaa5); }
 let mut pc: u32 = 0x4caaa5;
 loop { match pc {
 0x4caaa5 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x7ff00000u32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x7ff00000u32); }
  if cpu.zf { pc = 0x4caab7; continue; }
  pc = 0x4caab4; continue;
 }
 0x4caab4 => {
  { let v = cpu.rf64(0x0u32.wrapping_add(cpu.edx)); cpu.fpush(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4caab7 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xau32); cpu.esp = v; }
  { let v: u32 = cpu.eax | 0x7fff0000u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x6u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.shld32(cpu.eax, cpu.ecx, 11u32); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 11u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf80(0x0u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xau32); cpu.esp = v; }
  { cpu.and32(cpu.eax, 0x0u32); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004caae8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4caae8); }
 let mut pc: u32 = 0x4caae8;
 loop { match pc {
 0x4caae8 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x7ff00000u32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x7ff00000u32); }
  if cpu.zf { pc = 0x4caaf9; continue; }
  pc = 0x4caaf8; continue;
 }
 0x4caaf8 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4caaf9 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cadf7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cadf7); }
 let mut pc: u32 = 0x4cadf7;
 loop { match pc {
 0x4cadf7 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x4d5738u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if !cpu.cf { pc = 0x4cae14; continue; }
  pc = 0x4cae12; continue;
 }
 0x4cae12 => {
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  pc = 0x4cae14; continue;
 }
 0x4cae14 => {
  { let v = cpu.st(0); cpu.wf64(0xfffffff8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = 0x7ff00000u32; cpu.eax = v; }
  { let v: u32 = 0xfff00000u32; cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.ebp)), cpu.eax); }
  if !cpu.zf { pc = 0x4cae5a; continue; }
  pc = 0x4cae26; continue;
 }
 0x4cae26 => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), cpu.edx); }
  if !cpu.zf { pc = 0x4cae82; continue; }
  pc = 0x4cae2b; continue;
 }
 0x4cae2b => {
  { let v = cpu.rf64(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x4d5390u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if (!cpu.cf && !cpu.zf) { pc = 0x4cae9e; continue; }
  pc = 0x4cae39; continue;
 }
 0x4cae39 => {
  { let v = cpu.rf64(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x4d5390u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if cpu.cf { pc = 0x4caeb4; continue; }
  pc = 0x4cae47; continue;
 }
 0x4cae47 => {
  { let v = cpu.rf64(0x4feaf0u32); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  pc = 0x4caf22; continue;
 }
 0x4cae5a => {
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if !cpu.zf { pc = 0x4cae82; continue; }
  pc = 0x4cae5f; continue;
 }
 0x4cae5f => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), cpu.edx); }
  if !cpu.zf { pc = 0x4cae82; continue; }
  pc = 0x4cae64; continue;
 }
 0x4cae64 => {
  { let v = cpu.rf64(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x4d5390u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if (!cpu.cf && !cpu.zf) { pc = 0x4caeb4; continue; }
  pc = 0x4cae72; continue;
 }
 0x4cae72 => {
  { let v = cpu.rf64(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x4d5390u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if !cpu.cf { pc = 0x4cae47; continue; }
  pc = 0x4cae80; continue;
 }
 0x4cae80 => {
  pc = 0x4cae9e; continue;
 }
 0x4cae82 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), cpu.eax); }
  if !cpu.zf { pc = 0x4caeb8; continue; }
  pc = 0x4cae87; continue;
 }
 0x4cae87 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), cpu.edx); }
  if !cpu.zf { pc = 0x4caf22; continue; }
  pc = 0x4cae90; continue;
 }
 0x4cae90 => {
  { let v = cpu.rf64(0x10u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x4d5738u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if (cpu.cf || cpu.zf) { pc = 0x4caea6; continue; }
  pc = 0x4cae9e; continue;
 }
 0x4cae9e => {
  { let v = cpu.rf64(0x4feae8u32); cpu.fpush(v); }
  pc = 0x4caf1d; continue;
 }
 0x4caea6 => {
  { let v = cpu.rf64(0x10u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x4d5738u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if !cpu.cf { pc = 0x4caf1b; continue; }
  pc = 0x4caeb4; continue;
 }
 0x4caeb4 => {
  { cpu.fpush(0.0); }
  pc = 0x4caf1d; continue;
 }
 0x4caeb8 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if !cpu.zf { pc = 0x4caf22; continue; }
  pc = 0x4caebd; continue;
 }
 0x4caebd => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), cpu.edx); }
  if !cpu.zf { pc = 0x4caf22; continue; }
  pc = 0x4caec2; continue;
 }
 0x4caec2 => {
  { let v = cpu.rf64(0x10u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x4caecf); f_004caf27(cpu);
  { let v = cpu.rf64(0x10u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x4d5738u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if (cpu.cf || cpu.zf) { pc = 0x4caef6; continue; }
  pc = 0x4caee1; continue;
 }
 0x4caee1 => {
  { let v = cpu.rf64(0x4feae8u32); cpu.fpush(v); }
  { cpu.sub32(cpu.ecx, 0x1u32); }
  if !cpu.zf { pc = 0x4caeee; continue; }
  pc = 0x4caeec; continue;
 }
 0x4caeec => {
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  pc = 0x4caeee; continue;
 }
 0x4caeee => {
  { let v = cpu.st(0); cpu.wf64(0x10u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf64(0x10u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  pc = 0x4caf1d; continue;
 }
 0x4caef6 => {
  { let v = cpu.rf64(0x10u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x4d5738u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if !cpu.cf { pc = 0x4caf1b; continue; }
  pc = 0x4caf04; continue;
 }
 0x4caf04 => {
  { cpu.sub32(cpu.ecx, 0x1u32); }
  if !cpu.zf { pc = 0x4caf11; continue; }
  pc = 0x4caf09; continue;
 }
 0x4caf09 => {
  { let v = cpu.rf64(0x4feb08u32); cpu.fpush(v); }
  pc = 0x4caf13; continue;
 }
 0x4caf11 => {
  { cpu.fpush(0.0); }
  pc = 0x4caf13; continue;
 }
 0x4caf13 => {
  { let v = cpu.st(0); cpu.wf64(0x10u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf64(0x10u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  pc = 0x4caf1d; continue;
 }
 0x4caf1b => {
  { cpu.fpush(1.0); }
  pc = 0x4caf1d; continue;
 }
 0x4caf1d => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  pc = 0x4caf22; continue;
 }
 0x4caf22 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004caf27(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4caf27); }
 let mut pc: u32 = 0x4caf27;
 loop { match pc {
 0x4caf27 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x4caf39); f_004ce6fb(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and8((cpu.eax as u8), 0x90u8); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4caf88; continue; }
  pc = 0x4caf3f; continue;
 }
 0x4caf3f => {
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x4caf4c); f_004c7154(cpu);
  { let v = cpu.st(0); cpu.wf64(0xfffffff8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf64(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if !cpu.zf { pc = 0x4caf88; continue; }
  pc = 0x4caf5c; continue;
 }
 0x4caf5c => {
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(0) / cpu.rf64(0x4d61d8u32); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf64(0x8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x4caf75); f_004c7154(cpu);
  { let a = cpu.st(0); let b = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if !cpu.zf { pc = 0x4caf83; continue; }
  pc = 0x4caf7f; continue;
 }
 0x4caf7f => {
  { let v = 0x2u32; cpu.push(v); }
  pc = 0x4caf85; continue;
 }
 0x4caf83 => {
  { let v = 0x1u32; cpu.push(v); }
  pc = 0x4caf85; continue;
 }
 0x4caf85 => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4caf88 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004caf8c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4caf8c); }
 let mut pc: u32 = 0x4caf8c;
 loop { match pc {
 0x4caf8c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  if cpu.zf { pc = 0x4cb007; continue; }
  pc = 0x4cafa0; continue;
 }
 0x4cafa0 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x4cafea; continue; }
  pc = 0x4cafa4; continue;
 }
 0x4cafa4 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x4u32); cpu.eax = v; }
  if cpu.zf { pc = 0x4cafea; continue; }
  pc = 0x4cafa9; continue;
 }
 0x4cafa9 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x3u32); cpu.eax = v; }
  if cpu.zf { pc = 0x4cafea; continue; }
  pc = 0x4cafae; continue;
 }
 0x4cafae => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x4u32); cpu.eax = v; }
  if cpu.zf { pc = 0x4cafdd; continue; }
  pc = 0x4cafb3; continue;
 }
 0x4cafb3 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x6u32); cpu.eax = v; }
  if cpu.zf { pc = 0x4cafd0; continue; }
  pc = 0x4cafb8; continue;
 }
 0x4cafb8 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x4cafc3; continue; }
  pc = 0x4cafbb; continue;
 }
 0x4cafbb => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x4cb109; continue;
 }
 0x4cafc3 => {
  { let v: u32 = cpu.r32(0x9b3d4cu32); cpu.ebx = v; }
  { let v: u32 = 0x9b3d4cu32; cpu.edi = v; }
  pc = 0x4cb012; continue;
 }
 0x4cafd0 => {
  { let v: u32 = cpu.r32(0x9b3d48u32); cpu.ebx = v; }
  { let v: u32 = 0x9b3d48u32; cpu.edi = v; }
  pc = 0x4cb012; continue;
 }
 0x4cafdd => {
  { let v: u32 = cpu.r32(0x9b3d50u32); cpu.ebx = v; }
  { let v: u32 = 0x9b3d50u32; cpu.edi = v; }
  pc = 0x4cb012; continue;
 }
 0x4cafea => {
  cpu.push(0x4cafef); f_004c5953(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v = cpu.r32(0x50u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4caffc); f_004cb10e(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x8u32); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = v; }
  pc = 0x4cb024; continue;
 }
 0x4cb007 => {
  { let v: u32 = cpu.r32(0x9b3d44u32); cpu.ebx = v; }
  { let v: u32 = 0x9b3d44u32; cpu.edi = v; }
  pc = 0x4cb012; continue;
 }
 0x4cb012 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x4cb020); f_004c5a9a(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4cb024; continue;
 }
 0x4cb024 => {
  { cpu.sub32(cpu.ebx, 0x1u32); }
  if !cpu.zf { pc = 0x4cb03f; continue; }
  pc = 0x4cb029; continue;
 }
 0x4cb029 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x4cb107; continue; }
  pc = 0x4cb033; continue;
 }
 0x4cb033 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4cb039); f_004c5afb(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4cb107; continue;
 }
 0x4cb03f => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.sub32(cpu.ebx, cpu.ecx); }
  if !cpu.zf { pc = 0x4cb059; continue; }
  pc = 0x4cb045; continue;
 }
 0x4cb045 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if cpu.zf { pc = 0x4cb052; continue; }
  pc = 0x4cb04a; continue;
 }
 0x4cb04a => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x4cb051); f_004c5afb(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4cb052; continue;
 }
 0x4cb052 => {
  { let v = 0x3u32; cpu.push(v); }
  cpu.push(0x4cb059); f_004c48d5(cpu);
  pc = 0x4cb059; continue;
 }
 0x4cb059 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x8u32); }
  if cpu.zf { pc = 0x4cb06b; continue; }
  pc = 0x4cb061; continue;
 }
 0x4cb061 => {
  { cpu.sub32(cpu.eax, 0xbu32); }
  if cpu.zf { pc = 0x4cb06b; continue; }
  pc = 0x4cb066; continue;
 }
 0x4cb066 => {
  { cpu.sub32(cpu.eax, 0x4u32); }
  if !cpu.zf { pc = 0x4cb086; continue; }
  pc = 0x4cb06b; continue;
 }
 0x4cb06b => {
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { cpu.sub32(cpu.eax, 0x8u32); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x54u32.wrapping_add(cpu.esi), v); }
  if !cpu.zf { pc = 0x4cb0c2; continue; }
  pc = 0x4cb079; continue;
 }
 0x4cb079 => {
  { let v: u32 = cpu.r32(0x58u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = 0x8cu32; cpu.w32(0x58u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4cb086; continue;
 }
 0x4cb086 => {
  { cpu.sub32(cpu.eax, 0x8u32); }
  if !cpu.zf { pc = 0x4cb0c2; continue; }
  pc = 0x4cb08b; continue;
 }
 0x4cb08b => {
  { let v: u32 = cpu.r32(0x4ff3a8u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4ff3acu32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x4cb0c4; continue; }
  pc = 0x4cb09c; continue;
 }
 0x4cb09c => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  pc = 0x4cb0a2; continue;
 }
 0x4cb0a2 => {
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0xcu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1))) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x4ff3a8u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4ff3acu32); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.edx); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, cpu.edi); }
  if (cpu.sf != cpu.of) { pc = 0x4cb0a2; continue; }
  pc = 0x4cb0c0; continue;
 }
 0x4cb0c0 => {
  pc = 0x4cb0c4; continue;
 }
 0x4cb0c2 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x4cb0c4; continue;
 }
 0x4cb0c4 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x4cb0d2; continue; }
  pc = 0x4cb0ca; continue;
 }
 0x4cb0ca => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x4cb0d1); f_004c5afb(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4cb0d2; continue;
 }
 0x4cb0d2 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x8u32); }
  if !cpu.zf { pc = 0x4cb0e3; continue; }
  pc = 0x4cb0d8; continue;
 }
 0x4cb0d8 => {
  { let v = cpu.r32(0x58u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = 0x8u32; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x4cb0df); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4cb0f5; continue;
 }
 0x4cb0e3 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x4cb0e8); cpu.call(t);
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0xbu32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x4cb0f5; continue; }
  pc = 0x4cb0ef; continue;
 }
 0x4cb0ef => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x4u32); }
  if !cpu.zf { pc = 0x4cb107; continue; }
  pc = 0x4cb0f5; continue;
 }
 0x4cb0f5 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x8u32); }
  { let v: u32 = cpu.eax; cpu.w32(0x54u32.wrapping_add(cpu.esi), v); }
  if !cpu.zf { pc = 0x4cb107; continue; }
  pc = 0x4cb101; continue;
 }
 0x4cb101 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x58u32.wrapping_add(cpu.esi), v); }
  pc = 0x4cb107; continue;
 }
 0x4cb107 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4cb109; continue;
 }
 0x4cb109 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cb10e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cb10e); }
 let mut pc: u32 = 0x4cb10e;
 loop { match pc {
 0x4cb10e => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4ff3b4u32); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.edx)), cpu.esi); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  if cpu.zf { pc = 0x4cb137; continue; }
  pc = 0x4cb125; continue;
 }
 0x4cb125 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.edi.wrapping_mul(4)); cpu.edi = v; }
  pc = 0x4cb12b; continue;
 }
 0x4cb12b => {
  { let v: u32 = cpu.eax.wrapping_add(0xcu32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if !cpu.cf { pc = 0x4cb137; continue; }
  pc = 0x4cb132; continue;
 }
 0x4cb132 => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.eax)), cpu.esi); }
  if !cpu.zf { pc = 0x4cb12b; continue; }
  pc = 0x4cb137; continue;
 }
 0x4cb137 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.cf { pc = 0x4cb146; continue; }
  pc = 0x4cb141; continue;
 }
 0x4cb141 => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.eax)), cpu.esi); }
  if cpu.zf { pc = 0x4cb148; continue; }
  pc = 0x4cb146; continue;
 }
 0x4cb146 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4cb148; continue;
 }
 0x4cb148 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cb14b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cb14b); }
 let mut pc: u32 = 0x4cb14b;
 loop { match pc {
 0x4cb14b => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4cb156); f_004c5953(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v = cpu.r32(0x50u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x4cb163); f_004cb289(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x4cb27c; continue; }
  pc = 0x4cb16d; continue;
 }
 0x4cb16d => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x4cb27c; continue; }
  pc = 0x4cb17b; continue;
 }
 0x4cb17b => {
  { cpu.sub32(cpu.ebx, 0x5u32); }
  if !cpu.zf { pc = 0x4cb18c; continue; }
  pc = 0x4cb180; continue;
 }
 0x4cb180 => {
  { let v: u32 = cpu.and32(cpu.r32(0x8u32.wrapping_add(cpu.eax)), 0x0u32); cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x4cb285; continue;
 }
 0x4cb18c => {
  { cpu.sub32(cpu.ebx, 0x1u32); }
  if cpu.zf { pc = 0x4cb277; continue; }
  pc = 0x4cb195; continue;
 }
 0x4cb195 => {
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x54u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if !cpu.zf { pc = 0x4cb269; continue; }
  pc = 0x4cb1ad; continue;
 }
 0x4cb1ad => {
  { let v: u32 = cpu.r32(0x4ff3a8u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4ff3acu32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edx); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.sub32(cpu.edx, cpu.ecx); }
  if (cpu.sf == cpu.of) { pc = 0x4cb1e7; continue; }
  pc = 0x4cb1c0; continue;
 }
 0x4cb1c0 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.edx.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 2u32); cpu.ecx = v; }
  pc = 0x4cb1c6; continue;
 }
 0x4cb1c6 => {
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0xcu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.edi.wrapping_mul(1))) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.edi.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x4ff3a8u32); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x4ff3acu32); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(cpu.edi); cpu.ebx = v; }
  { cpu.sub32(cpu.edx, cpu.ebx); }
  if (cpu.sf != cpu.of) { pc = 0x4cb1c6; continue; }
  pc = 0x4cb1e4; continue;
 }
 0x4cb1e4 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  pc = 0x4cb1e7; continue;
 }
 0x4cb1e7 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x58u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { cpu.sub32(cpu.eax, 0xc000008eu32); }
  if !cpu.zf { pc = 0x4cb1fc; continue; }
  pc = 0x4cb1f3; continue;
 }
 0x4cb1f3 => {
  { let v: u32 = 0x83u32; cpu.w32(0x58u32.wrapping_add(cpu.esi), v); }
  pc = 0x4cb25a; continue;
 }
 0x4cb1fc => {
  { cpu.sub32(cpu.eax, 0xc0000090u32); }
  if !cpu.zf { pc = 0x4cb20c; continue; }
  pc = 0x4cb203; continue;
 }
 0x4cb203 => {
  { let v: u32 = 0x81u32; cpu.w32(0x58u32.wrapping_add(cpu.esi), v); }
  pc = 0x4cb25a; continue;
 }
 0x4cb20c => {
  { cpu.sub32(cpu.eax, 0xc0000091u32); }
  if !cpu.zf { pc = 0x4cb21c; continue; }
  pc = 0x4cb213; continue;
 }
 0x4cb213 => {
  { let v: u32 = 0x84u32; cpu.w32(0x58u32.wrapping_add(cpu.esi), v); }
  pc = 0x4cb25a; continue;
 }
 0x4cb21c => {
  { cpu.sub32(cpu.eax, 0xc0000093u32); }
  if !cpu.zf { pc = 0x4cb22c; continue; }
  pc = 0x4cb223; continue;
 }
 0x4cb223 => {
  { let v: u32 = 0x85u32; cpu.w32(0x58u32.wrapping_add(cpu.esi), v); }
  pc = 0x4cb25a; continue;
 }
 0x4cb22c => {
  { cpu.sub32(cpu.eax, 0xc000008du32); }
  if !cpu.zf { pc = 0x4cb23c; continue; }
  pc = 0x4cb233; continue;
 }
 0x4cb233 => {
  { let v: u32 = 0x82u32; cpu.w32(0x58u32.wrapping_add(cpu.esi), v); }
  pc = 0x4cb25a; continue;
 }
 0x4cb23c => {
  { cpu.sub32(cpu.eax, 0xc000008fu32); }
  if !cpu.zf { pc = 0x4cb24c; continue; }
  pc = 0x4cb243; continue;
 }
 0x4cb243 => {
  { let v: u32 = 0x86u32; cpu.w32(0x58u32.wrapping_add(cpu.esi), v); }
  pc = 0x4cb25a; continue;
 }
 0x4cb24c => {
  { cpu.sub32(cpu.eax, 0xc0000092u32); }
  if !cpu.zf { pc = 0x4cb25a; continue; }
  pc = 0x4cb253; continue;
 }
 0x4cb253 => {
  { let v: u32 = 0x8au32; cpu.w32(0x58u32.wrapping_add(cpu.esi), v); }
  pc = 0x4cb25a; continue;
 }
 0x4cb25a => {
  { let v = cpu.r32(0x58u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = 0x8u32; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x4cb261); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x58u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x4cb271; continue;
 }
 0x4cb269 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)) & 0x0u32; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x4cb270); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4cb271; continue;
 }
 0x4cb271 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x54u32.wrapping_add(cpu.esi), v); }
  pc = 0x4cb277; continue;
 }
 0x4cb277 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x4cb285; continue;
 }
 0x4cb27c => {
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x4d50f4u32); cpu.push(0x4cb285); cpu.call(t);
  pc = 0x4cb285; continue;
 }
 0x4cb285 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004cb289(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4cb289); }
 let mut pc: u32 = 0x4cb289;
 loop { match pc {
 0x4cb289 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4ff3b4u32); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edx)), cpu.esi); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  if cpu.zf { pc = 0x4cb2b0; continue; }
  pc = 0x4cb29f; continue;
 }
 0x4cb29f => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.edi.wrapping_mul(4)); cpu.edi = v; }
  pc = 0x4cb2a5; continue;
 }
 0x4cb2a5 => {
  { let v: u32 = cpu.eax.wrapping_add(0xcu32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if !cpu.cf { pc = 0x4cb2b0; continue; }
  pc = 0x4cb2ac; continue;
 }
 0x4cb2ac => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), cpu.esi); }
  if !cpu.zf { pc = 0x4cb2a5; continue; }
  pc = 0x4cb2b0; continue;
 }
 0x4cb2b0 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.cf { pc = 0x4cb2be; continue; }
  pc = 0x4cb2ba; continue;
 }
 0x4cb2ba => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), cpu.esi); }
  if cpu.zf { pc = 0x4cb2c0; continue; }
  pc = 0x4cb2be; continue;
 }
 0x4cb2be => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x4cb2c0; continue;
 }
 0x4cb2c0 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
