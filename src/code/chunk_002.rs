#![allow(warnings)]
use recomp_runtime::Cpu;
use super::*;

pub fn f_00415890(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x415890); }
 let mut pc: u32 = 0x415890;
 loop { match pc {
 0x415890 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d18c8u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x4158c3); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x4158de; continue; }
  pc = 0x4158d9; continue;
 }
 0x4158d9 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  pc = 0x4158e0; continue;
 }
 0x4158de => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x4158e0; continue;
 }
 0x4158e0 => {
  { let v: u32 = cpu.eax.wrapping_add(0xfffffffcu32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x4158f3); f_00405cc0(cpu);
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x4158fc); f_00405ce0(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x38u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = 0x4e0868u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u8 = 0x1u8; cpu.w8(0x30u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x415911); f_00407270(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = 0x2u8; cpu.w8(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if (cpu.sf == cpu.of) { pc = 0x41594c; continue; }
  pc = 0x415938; continue;
 }
 0x415938 => {
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x41594c; continue; }
  pc = 0x41593c; continue;
 }
 0x41593c => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x415943); f_004053b0(cpu);
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x415949); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x41594c; continue;
 }
 0x41594c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x415988; continue; }
  pc = 0x41595f; continue;
 }
 0x41595f => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x415984; continue; }
  pc = 0x415970; continue;
 }
 0x415970 => {
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x415984; continue; }
  pc = 0x415974; continue;
 }
 0x415974 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x41597b); f_004053b0(cpu);
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x415981); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x415984; continue;
 }
 0x415984 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  pc = 0x415988; continue;
 }
 0x415988 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x24u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x4159bd; continue; }
  pc = 0x415994; continue;
 }
 0x415994 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x4159b9; continue; }
  pc = 0x4159a5; continue;
 }
 0x4159a5 => {
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x4159b9; continue; }
  pc = 0x4159a9; continue;
 }
 0x4159a9 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x4159b0); f_004053b0(cpu);
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4159b6); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x4159b9; continue;
 }
 0x4159b9 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  pc = 0x4159bd; continue;
 }
 0x4159bd => {
  { let v: u32 = 0x4e0864u32; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x415a2c; continue; }
  pc = 0x4159c6; continue;
 }
 0x4159c6 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x4159d3; continue; }
  pc = 0x4159ce; continue;
 }
 0x4159ce => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ebp = v; }
  pc = 0x4159d5; continue;
 }
 0x4159d3 => {
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  pc = 0x4159d5; continue;
 }
 0x4159d5 => {
  { let v: u32 = 0x4e0864u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebp.wrapping_add(cpu.ecx); cpu.ebp = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x4159f5); f_00441d00(cpu);
  { let v: u32 = 0x4e0864u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x415a2c; continue;
 }
 0x415a2c => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x415a38); f_0042c460(cpu);
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  cpu.push(0x415a44); f_00414200(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x415a81; continue; }
  pc = 0x415a54; continue;
 }
 0x415a54 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x415a81; continue; }
  pc = 0x415a65; continue;
 }
 0x415a65 => {
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x415a81; continue; }
  pc = 0x415a69; continue;
 }
 0x415a69 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x415a78; continue; }
  pc = 0x415a6f; continue;
 }
 0x415a6f => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x415a75); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x415a78; continue;
 }
 0x415a78 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x415a7e); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x415a81; continue;
 }
 0x415a81 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00415aa0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x415aa0); }
 let mut pc: u32 = 0x415aa0;
 loop { match pc {
 0x415aa0 => {
  cpu.push(0x415aa5); f_00415ab0(cpu);
  pc = 0x415ae0; continue;
 }
 0x415ae0 => {
  { let v = 0x415af0u32; cpu.push(v); }
  cpu.push(0x415aea); f_004c1bee(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00415ab0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x415ab0); }
 let mut pc: u32 = 0x415ab0;
 loop { match pc {
 0x415ab0 => {
  { let v = 0x30u32; cpu.push(v); }
  { let v = 0x415b10u32; cpu.push(v); }
  { let v = 0x501bf8u32; cpu.push(v); }
  { let v = 0x4e06a0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x4e0870u32; cpu.push(v); }
  { let v: u32 = 0x501b90u32; cpu.ecx = v; }
  cpu.push(0x415ad2); f_004242c0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00415af0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x415af0); }
 let mut pc: u32 = 0x415af0;
 loop { match pc {
 0x415af0 => {
  { let v: u8 = cpu.r8(0x501b58u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x415b0e; continue; }
  pc = 0x415afc; continue;
 }
 0x415afc => {
  { let v: u8 = (cpu.ecx as u8) | (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x501b58u32, v); }
  { let v: u32 = 0x501b90u32; cpu.ecx = v; }
  pc = 0x4243d0; continue;
 }
 0x415b0e => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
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
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00415b10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x415b10); }
 let mut pc: u32 = 0x415b10;
 loop { match pc {
 0x415b10 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d18ebu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x30u32; cpu.push(v); }
  cpu.push(0x415b2e); f_00424780(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x415b50; continue; }
  pc = 0x415b41; continue;
 }
 0x415b41 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x415b48); f_00412990(cpu);
  { let v: u32 = 0x4d555cu32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x415b50; continue;
 }
 0x415b50 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00415b60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x415b60); }
 let mut pc: u32 = 0x415b60;
 loop { match pc {
 0x415b60 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x415b68); f_00415b90(cpu);
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.esp)), 0x1u8); }
  if cpu.zf { pc = 0x415b78; continue; }
  pc = 0x415b6f; continue;
 }
 0x415b6f => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x415b75); f_004247c0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x415b78; continue;
 }
 0x415b78 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00415b80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x415b80); }
 let mut pc: u32 = 0x415b80;
 loop { match pc {
 0x415b80 => {
  { let v: u32 = 0x501b90u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00415b90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x415b90); }
 let mut pc: u32 = 0x415b90;
 loop { match pc {
 0x415b90 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d1908u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x4d555cu32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x415bd0; continue; }
  pc = 0x415bc2; continue;
 }
 0x415bc2 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x415bc9); cpu.call(t);
  { let v: u32 = 0x0u32; cpu.w32(0x2cu32.wrapping_add(cpu.esi), v); }
  pc = 0x415bd0; continue;
 }
 0x415bd0 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x415bdf); f_00412d50(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00415bf0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x415bf0); }
 let mut pc: u32 = 0x415bf0;
 loop { match pc {
 0x415bf0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x415c25; continue; }
  pc = 0x415bfa; continue;
 }
 0x415bfa => {
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x415c25; continue; }
  pc = 0x415c01; continue;
 }
 0x415c01 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x415c0b); f_004161b0(cpu);
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  cpu.push(0x415c17); f_00437460(cpu);
  { let v: u32 = 0x0u32; cpu.w32(0x2cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x28u32.wrapping_add(cpu.esi), v); }
  pc = 0x415c25; continue;
 }
 0x415c25 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x415c2c); f_00414200(cpu);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00415c30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x415c30); }
 let mut pc: u32 = 0x415c30;
 loop { match pc {
 0x415c30 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d1946u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x415c5f); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v = 0x30u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x415c72); f_00424780(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  { let v: u8 = 0x1u8; cpu.w8(0x24u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x415c97; continue; }
  pc = 0x415c84; continue;
 }
 0x415c84 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x415c8b); f_00412990(cpu);
  { let v: u32 = 0x4d555cu32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  pc = 0x415c9b; continue;
 }
 0x415c97 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  pc = 0x415c9b; continue;
 }
 0x415c9b => {
  { let v = 0x50u32; cpu.push(v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x28u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x415ca6); f_004341e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u8 = 0x2u8; cpu.w8(0x24u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x415cc4; continue; }
  pc = 0x415cb6; continue;
 }
 0x415cb6 => {
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x415cc2); f_00435a20(cpu);
  pc = 0x415cc6; continue;
 }
 0x415cc4 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x415cc6; continue;
 }
 0x415cc6 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x2cu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.ecx), v); }
  if cpu.zf { pc = 0x415ead; continue; }
  pc = 0x415ce4; continue;
 }
 0x415ce4 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.esi)), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x415ead; continue; }
  pc = 0x415cec; continue;
 }
 0x415cec => {
  { let v = 0x2fu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x415cf4); f_004c2530(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x415ead; continue; }
  pc = 0x415cff; continue;
 }
 0x415cff => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if !cpu.zf { pc = 0x415d52; continue; }
  pc = 0x415d07; continue;
 }
 0x415d07 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x415d23); f_00441d00(cpu);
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
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x415de8; continue;
 }
 0x415d52 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x415de8; continue; }
  pc = 0x415d5a; continue;
 }
 0x415d5a => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x415d63); f_00441c70(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x415da2; continue; }
  pc = 0x415d6d; continue;
 }
 0x415d6d => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { cpu.sub32(cpu.esi, cpu.ecx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x415da2; continue; }
  pc = 0x415d76; continue;
 }
 0x415d76 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub8((cpu.ecx as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x415d94; continue; }
  pc = 0x415d82; continue;
 }
 0x415d82 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.sub8((cpu.ecx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x415d82; continue; }
  pc = 0x415d94; continue;
 }
 0x415d94 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)).wrapping_sub(cpu.edi); cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x415de8; continue;
 }
 0x415da2 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x415dbe); f_00441d00(cpu);
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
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
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x415de8; continue;
 }
 0x415de8 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x415df5; continue; }
  pc = 0x415df0; continue;
 }
 0x415df0 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  pc = 0x415df7; continue;
 }
 0x415df5 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x415df7; continue;
 }
 0x415df7 => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.eax); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x415e2d; continue; }
  pc = 0x415dfe; continue;
 }
 0x415dfe => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x415e07); f_00441c70(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x415e1e; continue; }
  pc = 0x415e0f; continue;
 }
 0x415e0f => {
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if (cpu.sf != cpu.of) { pc = 0x415e1e; continue; }
  pc = 0x415e13; continue;
 }
 0x415e13 => {
  { cpu.sub32(cpu.esi, cpu.r32(0xcu32.wrapping_add(cpu.eax))); }
  if (cpu.sf == cpu.of) { pc = 0x415e1e; continue; }
  pc = 0x415e18; continue;
 }
 0x415e18 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  pc = 0x415e23; continue;
 }
 0x415e1e => {
  { let v: u32 = 0x500a9cu32; cpu.eax = v; }
  pc = 0x415e23; continue;
 }
 0x415e23 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x2fu8); }
  if cpu.zf { pc = 0x415e2d; continue; }
  pc = 0x415e28; continue;
 }
 0x415e28 => {
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x415dfe; continue; }
  pc = 0x415e2d; continue;
 }
 0x415e2d => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x415e41); f_00405cc0(cpu);
  { let v: u32 = 0x40u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x415e4a); f_00405ce0(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = 0x3u8; cpu.w8(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { cpu.sub32(cpu.edx, cpu.ebx); }
  if (cpu.sf == cpu.of) { pc = 0x415e79; continue; }
  pc = 0x415e6e; continue;
 }
 0x415e6e => {
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x415e79; continue; }
  pc = 0x415e72; continue;
 }
 0x415e72 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x415e79); f_00405520(cpu);
  pc = 0x415e79; continue;
 }
 0x415e79 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x415ebb; continue; }
  pc = 0x415e8b; continue;
 }
 0x415e8b => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.ebx); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x415ea7; continue; }
  pc = 0x415e9c; continue;
 }
 0x415e9c => {
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x415ea7; continue; }
  pc = 0x415ea0; continue;
 }
 0x415ea0 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x415ea7); f_00405520(cpu);
  pc = 0x415ea7; continue;
 }
 0x415ea7 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  pc = 0x415ebb; continue;
 }
 0x415ead => {
  { let v = 0x500a98u32; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x415ebb); f_00406d20(cpu);
  pc = 0x415ebb; continue;
 }
 0x415ebb => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = 0x4e0880u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x500a98u32; cpu.push(v); }
  cpu.push(0x415ed5); f_00412e60(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x415f12; continue; }
  pc = 0x415ee5; continue;
 }
 0x415ee5 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x415f12; continue; }
  pc = 0x415ef6; continue;
 }
 0x415ef6 => {
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x415f12; continue; }
  pc = 0x415efa; continue;
 }
 0x415efa => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x415f09; continue; }
  pc = 0x415f00; continue;
 }
 0x415f00 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x415f06); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x415f09; continue;
 }
 0x415f09 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x415f0f); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x415f12; continue;
 }
 0x415f12 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00415f30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x415f30); }
 let mut pc: u32 = 0x415f30;
 loop { match pc {
 0x415f30 => {
  cpu.push(0x415f35); f_00415f40(cpu);
  pc = 0x415f70; continue;
 }
 0x415f70 => {
  { let v = 0x415f80u32; cpu.push(v); }
  cpu.push(0x415f7a); f_004c1bee(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00415f40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x415f40); }
 let mut pc: u32 = 0x415f40;
 loop { match pc {
 0x415f40 => {
  { let v = 0x28u32; cpu.push(v); }
  { let v = 0x415fa0u32; cpu.push(v); }
  { let v = 0x501c00u32; cpu.push(v); }
  { let v = 0x4e06a0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x4e0884u32; cpu.push(v); }
  { let v: u32 = 0x501b60u32; cpu.ecx = v; }
  cpu.push(0x415f62); f_004242c0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00415f80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x415f80); }
 let mut pc: u32 = 0x415f80;
 loop { match pc {
 0x415f80 => {
  { let v: u8 = cpu.r8(0x501b5au32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x415f9e; continue; }
  pc = 0x415f8c; continue;
 }
 0x415f8c => {
  { let v: u8 = (cpu.ecx as u8) | (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x501b5au32, v); }
  { let v: u32 = 0x501b60u32; cpu.ecx = v; }
  pc = 0x4243d0; continue;
 }
 0x415f9e => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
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
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00415fa0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x415fa0); }
 let mut pc: u32 = 0x415fa0;
 loop { match pc {
 0x415fa0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d195bu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x28u32; cpu.push(v); }
  cpu.push(0x415fbe); f_00424780(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x415fe0; continue; }
  pc = 0x415fd1; continue;
 }
 0x415fd1 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x415fd8); f_00412990(cpu);
  { let v: u32 = 0x4d5408u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x415fe0; continue;
 }
 0x415fe0 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00415ff0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x415ff0); }
 let mut pc: u32 = 0x415ff0;
 loop { match pc {
 0x415ff0 => {
  { let v: u32 = 0x501b60u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00416000(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x416000); }
 let mut pc: u32 = 0x416000;
 loop { match pc {
 0x416000 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d1980u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x416032); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = 0x2cu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x4e0898u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x416052); f_00407270(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if (cpu.sf == cpu.of) { pc = 0x41608d; continue; }
  pc = 0x416079; continue;
 }
 0x416079 => {
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x41608d; continue; }
  pc = 0x41607d; continue;
 }
 0x41607d => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x416084); f_004053b0(cpu);
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x41608a); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x41608d; continue;
 }
 0x41608d => {
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x1cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x4160cc; continue; }
  pc = 0x41609f; continue;
 }
 0x41609f => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x4160c4; continue; }
  pc = 0x4160b0; continue;
 }
 0x4160b0 => {
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x4160c4; continue; }
  pc = 0x4160b4; continue;
 }
 0x4160b4 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x4160bb); f_004053b0(cpu);
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4160c1); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x4160c4; continue;
 }
 0x4160c4 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  pc = 0x4160cc; continue;
 }
 0x4160cc => {
  { let v: u32 = 0x4e0864u32; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x41613d; continue; }
  pc = 0x4160d5; continue;
 }
 0x4160d5 => {
  { cpu.sub32(cpu.esi, cpu.ebx); }
  { let v = cpu.ebp; cpu.push(v); }
  if cpu.zf { pc = 0x4160df; continue; }
  pc = 0x4160da; continue;
 }
 0x4160da => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ebp = v; }
  pc = 0x4160e1; continue;
 }
 0x4160df => {
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  pc = 0x4160e1; continue;
 }
 0x4160e1 => {
  { let v: u32 = 0x4e0864u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebp.wrapping_add(cpu.ecx); cpu.ebp = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x416101); f_00441d00(cpu);
  { let v: u32 = 0x4e0864u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  pc = 0x41613d; continue;
 }
 0x41613d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x416145); f_0042c460(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  cpu.push(0x416151); f_00414200(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x41618e; continue; }
  pc = 0x416161; continue;
 }
 0x416161 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x41618e; continue; }
  pc = 0x416172; continue;
 }
 0x416172 => {
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x41618e; continue; }
  pc = 0x416176; continue;
 }
 0x416176 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x416185; continue; }
  pc = 0x41617c; continue;
 }
 0x41617c => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x416182); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x416185; continue;
 }
 0x416185 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x41618b); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x41618e; continue;
 }
 0x41618e => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004161b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4161b0); }
 let mut pc: u32 = 0x4161b0;
 loop { match pc {
 0x4161b0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d19c1u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x2cu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x4162f3; continue; }
  pc = 0x4161df; continue;
 }
 0x4161df => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x4161e6); f_004c2090(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x4161f7; continue; }
  pc = 0x4161ed; continue;
 }
 0x4161ed => {
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x4161f7; continue;
 }
 0x4161f7 => {
  { let v: u32 = cpu.esi; cpu.w32(0x20u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ebp = v; }
  { cpu.and32(cpu.ebp, cpu.ebp); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x41625e; continue; }
  pc = 0x416208; continue;
 }
 0x416208 => {
  { let v: u32 = 0x1u32; cpu.ebp = v; }
  { let v = 0x28u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x416217); f_004c2090(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.ebp; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x41624d; continue; }
  pc = 0x416226; continue;
 }
 0x416226 => {
  { let v = 0x407ab0u32; cpu.push(v); }
  { let v = 0x4079a0u32; cpu.push(v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax); cpu.edi = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0x24u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x41623e); f_004c2140(cpu);
  { let v: u32 = 0xffffffffu32; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x4162f3; continue;
 }
 0x41624d => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x4162f3; continue;
 }
 0x41625e => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x416270; continue; }
  pc = 0x41626d; continue;
 }
 0x41626d => {
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x416270; continue;
 }
 0x416270 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(8)); cpu.eax = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax.wrapping_mul(4)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x416283); f_004c2090(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x2u32; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x4162b0; continue; }
  pc = 0x416296; continue;
 }
 0x416296 => {
  { let v = 0x407ab0u32; cpu.push(v); }
  { let v = 0x4079a0u32; cpu.push(v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax); cpu.ebx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x24u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x4162ae); f_004c2140(cpu);
  pc = 0x4162b2; continue;
 }
 0x4162b0 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x4162b2; continue;
 }
 0x4162b2 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4162e1; continue; }
  pc = 0x4162c5; continue;
 }
 0x4162c5 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x4162c7; continue;
 }
 0x4162c7 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ebp.wrapping_mul(1)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  cpu.push(0x4162d6); f_0040f510(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x24u32); cpu.edi = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x4162c7; continue; }
  pc = 0x4162e1; continue;
 }
 0x4162e1 => {
  { cpu.and32(cpu.ebp, cpu.ebp); }
  if cpu.zf { pc = 0x4162ef; continue; }
  pc = 0x4162e5; continue;
 }
 0x4162e5 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = 0x3u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x4162ef); cpu.call(t);
  pc = 0x4162ef; continue;
 }
 0x4162ef => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  pc = 0x4162f3; continue;
 }
 0x4162f3 => {
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x416301); f_004333f0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = 0x3u32; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), 0x0u32); }
  if !cpu.zf { pc = 0x41631a; continue; }
  pc = 0x416311; continue;
 }
 0x416311 => {
  { let v = 0xau32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x41631a); f_00407450(cpu);
  pc = 0x41631a; continue;
 }
 0x41631a => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if !cpu.zf { pc = 0x41632f; continue; }
  pc = 0x416324; continue;
 }
 0x416324 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x41632f); f_00407450(cpu);
  pc = 0x41632f; continue;
 }
 0x41632f => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = cpu.r16(0x20u32.wrapping_add(cpu.esp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = cpu.r16(0x22u32.wrapping_add(cpu.esp)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0xau32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  cpu.push(0x416366); f_004053c0(cpu);
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  cpu.push(0x41638e); f_0040c380(cpu);
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x4u32; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4163d7; continue; }
  pc = 0x4163b3; continue;
 }
 0x4163b3 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x4163cf; continue; }
  pc = 0x4163c4; continue;
 }
 0x4163c4 => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x4163cf; continue; }
  pc = 0x4163c8; continue;
 }
 0x4163c8 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x4163cf); f_00405520(cpu);
  pc = 0x4163cf; continue;
 }
 0x4163cf => {
  { let v: u32 = 0x0u32; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  pc = 0x4163d7; continue;
 }
 0x4163d7 => {
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x4163e8); f_00424820(cpu);
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x38u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041636f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41636f); }
 let mut pc: u32 = 0x41636f;
 loop { match pc {
 0x41636f => {
  { let v: u8 = (cpu.eax as u8) | 0x8bu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u8 = (cpu.eax as u8) & 0x34u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  cpu.push(0x41638e); f_0040c380(cpu);
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x4u32; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4163d7; continue; }
  pc = 0x4163b3; continue;
 }
 0x4163b3 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x4163cf; continue; }
  pc = 0x4163c4; continue;
 }
 0x4163c4 => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x4163cf; continue; }
  pc = 0x4163c8; continue;
 }
 0x4163c8 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x4163cf); f_00405520(cpu);
  pc = 0x4163cf; continue;
 }
 0x4163cf => {
  { let v: u32 = 0x0u32; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  pc = 0x4163d7; continue;
 }
 0x4163d7 => {
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x4163e8); f_00424820(cpu);
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x38u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00416400(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x416400); }
 let mut pc: u32 = 0x416400;
 loop { match pc {
 0x416400 => {
  cpu.push(0x416405); f_00416410(cpu);
  pc = 0x416430; continue;
 }
 0x416430 => {
  { let v = 0x416440u32; cpu.push(v); }
  cpu.push(0x41643a); f_004c1bee(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00416410(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x416410); }
 let mut pc: u32 = 0x416410;
 loop { match pc {
 0x416410 => {
  { let v = 0x4e08d0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4e08c0u32; cpu.push(v); }
  { let v: u32 = 0x501c40u32; cpu.ecx = v; }
  cpu.push(0x41642a); f_004360b0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00416440(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x416440); }
 let mut pc: u32 = 0x416440;
 loop { match pc {
 0x416440 => {
  { let v: u32 = 0x501c40u32; cpu.ecx = v; }
  f_00436830(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00416450(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x416450); }
 let mut pc: u32 = 0x416450;
 loop { match pc {
 0x416450 => {
  cpu.push(0x416455); f_00416460(cpu);
  pc = 0x416490; continue;
 }
 0x416490 => {
  { let v = 0x4164a0u32; cpu.push(v); }
  cpu.push(0x41649a); f_004c1bee(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00416460(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x416460); }
 let mut pc: u32 = 0x416460;
 loop { match pc {
 0x416460 => {
  { let v = 0x180u32; cpu.push(v); }
  { let v = 0x4164c0u32; cpu.push(v); }
  { let v = 0x4e08a8u32; cpu.push(v); }
  { let v = 0x4df63cu32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x4e08f8u32; cpu.push(v); }
  { let v: u32 = 0x501c10u32; cpu.ecx = v; }
  cpu.push(0x416485); f_004242c0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004164a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4164a0); }
 let mut pc: u32 = 0x4164a0;
 loop { match pc {
 0x4164a0 => {
  { let v: u8 = cpu.r8(0x501c08u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x4164be; continue; }
  pc = 0x4164ac; continue;
 }
 0x4164ac => {
  { let v: u8 = (cpu.ecx as u8) | (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x501c08u32, v); }
  { let v: u32 = 0x501c10u32; cpu.ecx = v; }
  pc = 0x4243d0; continue;
 }
 0x4164be => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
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
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004164c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4164c0); }
 let mut pc: u32 = 0x4164c0;
 loop { match pc {
 0x4164c0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d19dbu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x180u32; cpu.push(v); }
  cpu.push(0x4164e0); f_00424780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x416509; continue; }
  pc = 0x4164f3; continue;
 }
 0x4164f3 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x4164fa); f_00416530(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x416509 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00416520(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x416520); }
 let mut pc: u32 = 0x416520;
 loop { match pc {
 0x416520 => {
  { let v: u32 = 0x501c10u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00416530(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x416530); }
 let mut pc: u32 = 0x416530;
 loop { match pc {
 0x416530 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d19f8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x41654d); f_0049d320(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x160u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x164u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x168u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x16cu32.wrapping_add(cpu.esi), v); }
  { let v: u8 = 0x1u8; cpu.w8(0x170u32.wrapping_add(cpu.esi), v); }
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
pub fn f_0041656c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41656c); }
 let mut pc: u32 = 0x41656c;
 loop { match pc {
 0x41656c => {
  { let a = cpu.r8(0x1u32.wrapping_add(cpu.eax)); let b = ((cpu.edx >> 8) as u8); { let v: u8 = b; cpu.w8(0x1u32.wrapping_add(cpu.eax), v); } { let v: u8 = a; cpu.edx = (cpu.edx & 0xffff00ff) | ((v as u32) << 8); } }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edi.wrapping_add(cpu.eax); cpu.edi = v; }
  { let a = cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1))); let b = ((cpu.edx >> 8) as u8); { let v: u8 = b; cpu.w8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); } { let v: u8 = a; cpu.edx = (cpu.edx & 0xffff00ff) | ((v as u32) << 8); } }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ebx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.add8(((cpu.ebx >> 8) as u8), (cpu.eax as u8)); cpu.ebx = (cpu.ebx & 0xffff00ff) | ((v as u32) << 8); }
  { cpu.push(0x2b); }
  if cpu.of { pc = 0x4165d5; continue; }
  pc = 0x416580; continue;
 }
 0x416580 => {
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u8 = cpu.r8(0x9b2168u32.wrapping_add(cpu.ecx)).wrapping_add(((cpu.eax >> 8) as u8)); cpu.w8(0x9b2168u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x178u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x1f4u32; cpu.w32(0x17cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4165d5 => {
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(((cpu.eax >> 8) as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x64u32.wrapping_add(cpu.eax)).wrapping_add((cpu.edx as u8)); cpu.w8(0x64u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x160u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x41661d; continue; }
  pc = 0x4165fe; continue;
 }
 0x4165fe => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.eax); cpu.edi = v; }
  { let v = 0x49a0c0u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x416613); f_004c21c2(cpu);
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x416619); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x41661d; continue;
 }
 0x41661d => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x160u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x164u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x168u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x41663e); f_0049d760(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041656e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41656e); }
 let mut pc: u32 = 0x41656e;
 loop { match pc {
 0x41656e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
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
pub fn f_004165b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4165b0); }
 let mut pc: u32 = 0x4165b0;
 loop { match pc {
 0x4165b0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x4165b8); f_004165d0(cpu);
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.esp)), 0x1u8); }
  if cpu.zf { pc = 0x4165c8; continue; }
  pc = 0x4165bf; continue;
 }
 0x4165bf => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4165c5); f_004247c0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x4165c8; continue;
 }
 0x4165c8 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004165d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4165d0); }
 let mut pc: u32 = 0x4165d0;
 loop { match pc {
 0x4165d0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d1a18u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x160u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x41661d; continue; }
  pc = 0x4165fe; continue;
 }
 0x4165fe => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.eax); cpu.edi = v; }
  { let v = 0x49a0c0u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x416613); f_004c21c2(cpu);
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x416619); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x41661d; continue;
 }
 0x41661d => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x160u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x164u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x168u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x41663e); f_0049d760(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00416650(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x416650); }
 let mut pc: u32 = 0x416650;
 loop { match pc {
 0x416650 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = (cpu.r32(0x9b216cu32) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = 0x4df6b0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0x0u32; cpu.push(v); }
  let t = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.push(0x41667b); cpu.call(t);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x1cu32.wrapping_add(cpu.eax)); cpu.push(0x416689); cpu.call(t);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x20u32.wrapping_add(cpu.edx)); cpu.push(0x416695); cpu.call(t);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x24u32.wrapping_add(cpu.edx)); cpu.push(0x4166a1); cpu.call(t);
  { let v = 0x9b2118u32; cpu.push(v); }
  { let v = 0x9b2118u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x4166b3); f_0041af60(cpu);
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x4166bc); f_004166e0(cpu);
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.edi)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4d55b0u32); cpu.set_st(0, v); }
  cpu.push(0x4166c9); f_004c22b8(cpu);
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x17cu32.wrapping_add(cpu.esi), v); }
  cpu.push(0x4166d6); f_00416db0(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004166e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4166e0); }
 let mut pc: u32 = 0x4166e0;
 loop { match pc {
 0x4166e0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xccu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x4166f8); f_004b0690(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x4u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.esp)) / cpu.st(0); cpu.set_st(0, v); }
  cpu.push(0x416709); f_004c22b8(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x16cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00416720(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x416720); }
 let mut pc: u32 = 0x416720;
 loop { match pc {
 0x416720 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d1a40u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x164u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if !cpu.zf { pc = 0x41683a; continue; }
  pc = 0x416752; continue;
 }
 0x416752 => {
  { let v: u32 = 0x500a98u32; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4167ad; continue; }
  pc = 0x41675f; continue;
 }
 0x41675f => {
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x41677c); f_00441d00(cpu);
  { let v: u32 = 0x500a98u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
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
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x4167ca; continue;
 }
 0x4167ad => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x4167ba); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x4167ca; continue;
 }
 0x4167ca => {
  { let v: u32 = cpu.r32(0x160u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = 0x160u32.wrapping_add(cpu.ebx); cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.edi; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x4167e7; continue; }
  pc = 0x4167de; continue;
 }
 0x4167de => {
  { let v = 0xau32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x4167e7); f_00416de0(cpu);
  pc = 0x4167e7; continue;
 }
 0x4167e7 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if !cpu.zf { pc = 0x4167fc; continue; }
  pc = 0x4167f1; continue;
 }
 0x4167f1 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x4167fc); f_00416de0(cpu);
  pc = 0x4167fc; continue;
 }
 0x4167fc => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  cpu.push(0x416816); f_004053c0(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x416838; continue; }
  pc = 0x416833; continue;
 }
 0x416833 => {
  cpu.push(0x416838); f_004053c0(cpu);
  pc = 0x416838; continue;
 }
 0x416838 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x41683a; continue;
 }
 0x41683a => {
  { let v: u32 = cpu.r32(0x164u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = 0x160u32.wrapping_add(cpu.ebx); cpu.ebp = v; }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41684f; continue; }
  pc = 0x41684a; continue;
 }
 0x41684a => {
  { cpu.sub32(cpu.esi, cpu.r32(0x4u32.wrapping_add(cpu.ebp))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41685e; continue; }
  pc = 0x41684f; continue;
 }
 0x41684f => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x41685b); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x41685e; continue;
 }
 0x41685e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.esi = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x4169a2; continue; }
  pc = 0x416873; continue;
 }
 0x416873 => {
  { cpu.sub8((cpu.eax as u8), 0xau8); }
  if !cpu.zf { pc = 0x41697a; continue; }
  pc = 0x41687b; continue;
 }
 0x41687b => {
  { let v: u32 = 0x500a98u32; cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x4168da; continue; }
  pc = 0x416888; continue;
 }
 0x416888 => {
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4168a5); f_00441d00(cpu);
  { let v: u32 = 0x500a98u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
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
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  pc = 0x4168f7; continue;
 }
 0x4168da => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x4168e7); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x4168f7; continue;
 }
 0x4168f7 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if !cpu.zf { pc = 0x41690f; continue; }
  pc = 0x416906; continue;
 }
 0x416906 => {
  { let v = 0xau32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x41690f); f_00416de0(cpu);
  pc = 0x41690f; continue;
 }
 0x41690f => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if !cpu.zf { pc = 0x416924; continue; }
  pc = 0x416919; continue;
 }
 0x416919 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.edx = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x416924); f_00416de0(cpu);
  pc = 0x416924; continue;
 }
 0x416924 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.ecx = v; }
  cpu.push(0x416937); f_00406cc0(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.edi); }
  if cpu.zf { pc = 0x416953; continue; }
  pc = 0x41694e; continue;
 }
 0x41694e => {
  cpu.push(0x416953); f_004053c0(cpu);
  pc = 0x416953; continue;
 }
 0x416953 => {
  { let v: u32 = cpu.r32(0x164u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x416962; continue; }
  pc = 0x41695d; continue;
 }
 0x41695d => {
  { cpu.sub32(cpu.esi, cpu.r32(0x4u32.wrapping_add(cpu.ebp))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x416971; continue; }
  pc = 0x416962; continue;
 }
 0x416962 => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x41696e); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x416971; continue;
 }
 0x416971 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.esi = v; }
  pc = 0x41698f; continue;
 }
 0x41697a => {
  { let v: u32 = 0x12u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x12u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x17u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x41698f); f_00406790(cpu);
  pc = 0x41698f; continue;
 }
 0x41698f => {
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if !cpu.zf { pc = 0x416873; continue; }
  pc = 0x4169a2; continue;
 }
 0x4169a2 => {
  { cpu.sub32(cpu.esi, cpu.edi); }
  if cpu.zf { pc = 0x4169c1; continue; }
  pc = 0x4169a6; continue;
 }
 0x4169a6 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if cpu.zf { pc = 0x4169c1; continue; }
  pc = 0x4169ac; continue;
 }
 0x4169ac => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.esi)), 0x80u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4169c1; continue; }
  pc = 0x4169b5; continue;
 }
 0x4169b5 => {
  { let v = 0x4e0864u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x4169c1); f_00416720(cpu);
  pc = 0x4169c1; continue;
 }
 0x4169c1 => {
  { cpu.sub32(cpu.r32(0x16cu32.wrapping_add(cpu.ebx)), cpu.edi); }
  if (cpu.sf == cpu.of) { pc = 0x4169d3; continue; }
  pc = 0x4169c9; continue;
 }
 0x4169c9 => {
  { let v: u32 = 0x1u32; cpu.w32(0x16cu32.wrapping_add(cpu.ebx), v); }
  pc = 0x4169d3; continue;
 }
 0x4169d3 => {
  { let v: u32 = cpu.r32(0x164u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x16cu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x416a42; continue; }
  pc = 0x4169e3; continue;
 }
 0x4169e3 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ebp)), cpu.edi); }
  if !cpu.zf { pc = 0x4169f7; continue; }
  pc = 0x4169e8; continue;
 }
 0x4169e8 => {
  { let v = 0x4df3b8u32; cpu.push(v); }
  cpu.push(0x4169f2); f_0042d2a0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x416a32; continue;
 }
 0x4169f7 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x416a23; continue; }
  pc = 0x4169ff; continue;
 }
 0x4169ff => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ebp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x416a32; continue; }
  pc = 0x416a09; continue;
 }
 0x416a09 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.ecx = v; }
  cpu.push(0x416a19); f_00406cc0(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x416a09; continue; }
  pc = 0x416a21; continue;
 }
 0x416a21 => {
  pc = 0x416a32; continue;
 }
 0x416a23 => {
  { let v = 0x4df388u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x416a2f); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x416a32; continue;
 }
 0x416a32 => {
  { let v: u32 = cpu.r32(0x164u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x16cu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4169e3; continue; }
  pc = 0x416a42; continue;
 }
 0x416a42 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x416a49); f_00416a60(cpu);
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00416a60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x416a60); }
 let mut pc: u32 = 0x416a60;
 loop { match pc {
 0x416a60 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x416a68); f_00416d50(cpu);
  { let v: u32 = cpu.r32(0x174u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x416a80; continue; }
  pc = 0x416a72; continue;
 }
 0x416a72 => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if cpu.zf { pc = 0x416a80; continue; }
  pc = 0x416a77; continue;
 }
 0x416a77 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x416a80); f_00416a90(cpu);
  pc = 0x416a80; continue;
 }
 0x416a80 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00416a90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x416a90); }
 let mut pc: u32 = 0x416a90;
 loop { match pc {
 0x416a90 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x174u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x9b2168u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x178u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x416aae); f_00416db0(cpu);
  { cpu.sub32(cpu.edi, 0x2u32); }
  if !cpu.zf { pc = 0x416aba; continue; }
  pc = 0x416ab3; continue;
 }
 0x416ab3 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x416aba); f_00416d50(cpu);
  pc = 0x416aba; continue;
 }
 0x416aba => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00416ac0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x416ac0); }
 let mut pc: u32 = 0x416ac0;
 loop { match pc {
 0x416ac0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x24u32); cpu.esp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x174u32.wrapping_add(cpu.esi)); cpu.ebp = v; }
  { cpu.sub32(cpu.ebp, 0x2u32); }
  if cpu.zf { pc = 0x416c3e; continue; }
  pc = 0x416ad6; continue;
 }
 0x416ad6 => {
  { cpu.sub32(cpu.ebp, 0x3u32); }
  if cpu.zf { pc = 0x416c3e; continue; }
  pc = 0x416adf; continue;
 }
 0x416adf => {
  { let v: u32 = cpu.r32(0x9b2168u32); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x17cu32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x178u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = 0x10624dd3u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.edi); cpu.ecx = v; }
  { let v: u32 = cpu.imul2_32(cpu.ecx, cpu.ebx); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.imul32(v); }
  { let v: u32 = cpu.sar32(cpu.edx, 6u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.shr32(cpu.eax, 31u32); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 3u32); cpu.eax = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ebx; cpu.idiv32(v); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edi); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x178u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, 0x0u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  if cpu.zf { pc = 0x416bc4; continue; }
  pc = 0x416b33; continue;
 }
 0x416b33 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x416b62; continue; }
  pc = 0x416b36; continue;
 }
 0x416b36 => {
  { let v: u32 = 0x14u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = 0x3u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x416b5d); f_00416a90(cpu);
  pc = 0x416c32; continue;
 }
 0x416b62 => {
  { let v = (cpu.r32(0x8u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x14u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x1cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf32(0x24u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf32(0x28u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = (cpu.r32(0x9b216cu32) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if !cpu.zf { pc = 0x416c30; continue; }
  pc = 0x416bb5; continue;
 }
 0x416bb5 => {
  { let v = cpu.st(0); cpu.wf32(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0x3u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x416bc2); f_00416a90(cpu);
  pc = 0x416c32; continue;
 }
 0x416bc4 => {
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x8u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x14u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x1cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf32(0x24u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf32(0x28u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = (cpu.r32(0x9b216cu32) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) - cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if cpu.zf { pc = 0x416c30; continue; }
  pc = 0x416c21; continue;
 }
 0x416c21 => {
  { let v = cpu.st(0); cpu.wf32(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x416c2e); f_00416a90(cpu);
  pc = 0x416c32; continue;
 }
 0x416c30 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  pc = 0x416c32; continue;
 }
 0x416c32 => {
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x416c3e); f_0049ed90(cpu);
  pc = 0x416c3e; continue;
 }
 0x416c3e => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x24u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00416c50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x416c50); }
 let mut pc: u32 = 0x416c50;
 loop { match pc {
 0x416c50 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x416c5c); f_00416ac0(cpu);
  { let v: u32 = cpu.r32(0x74u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x80u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xccu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  cpu.push(0x416c86); f_004b0320(cpu);
  { let v: u32 = cpu.r32(0xccu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x164u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  cpu.push(0x416c97); f_004b0690(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xccu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = (cpu.r32(0x8u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esi)) - cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x416cb1); f_004b0690(cpu);
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0xcu32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x8u32.wrapping_add(cpu.esp)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x416d43; continue; }
  pc = 0x416cc6; continue;
 }
 0x416cc6 => {
  { cpu.sub32(cpu.edi, 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x416d43; continue; }
  pc = 0x416ccb; continue;
 }
 0x416ccb => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x416cd7; continue; }
  pc = 0x416ccf; continue;
 }
 0x416ccf => {
  { cpu.sub32(cpu.edi, cpu.r32(0x164u32.wrapping_add(cpu.esi))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x416ce6; continue; }
  pc = 0x416cd7; continue;
 }
 0x416cd7 => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x416ce3); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x416ce6; continue;
 }
 0x416ce6 => {
  { let v: u32 = cpu.r32(0x160u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax).wrapping_add(cpu.edi.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xccu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x416d07); f_004b0360(cpu);
  { let v: u32 = cpu.r32(0xccu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  cpu.push(0x416d12); f_004b0690(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xccu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = (cpu.r32(0xcu32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.esp)) - cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x416d2e); f_004b0690(cpu);
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0xcu32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x8u32.wrapping_add(cpu.esp)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if !cpu.zf { pc = 0x416cc6; continue; }
  pc = 0x416d43; continue;
 }
 0x416d43 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00416d50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x416d50); }
 let mut pc: u32 = 0x416d50;
 loop { match pc {
 0x416d50 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x174u32.wrapping_add(cpu.esi)), 0x2u32); }
  if !cpu.zf { pc = 0x416d7a; continue; }
  pc = 0x416d5c; continue;
 }
 0x416d5c => {
  { let v = 0x501c40u32; cpu.push(v); }
  cpu.push(0x416d66); f_004379a0(cpu);
  { let v: u32 = cpu.r32(0x4d556cu32); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x501c40u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x416d7a); f_0040a690(cpu);
  pc = 0x416d7a; continue;
 }
 0x416d7a => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00416d80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x416d80); }
 let mut pc: u32 = 0x416d80;
 loop { match pc {
 0x416d80 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x416d87); f_00416a90(cpu);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00416d90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x416d90); }
 let mut pc: u32 = 0x416d90;
 loop { match pc {
 0x416d90 => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.esp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x170u32.wrapping_add(cpu.ecx), v); }
  cpu.push(0x416d9f); f_00416db0(cpu);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00416db0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x416db0); }
 let mut pc: u32 = 0x416db0;
 loop { match pc {
 0x416db0 => {
  { let v: u8 = cpu.r8(0x170u32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if !cpu.zf { pc = 0x416dc2; continue; }
  pc = 0x416dba; continue;
 }
 0x416dba => {
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x416dc1); f_0049e7a0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x416dc2 => {
  { cpu.sub32(cpu.r32(0x174u32.wrapping_add(cpu.ecx)), 0x3u32); }
  { let v: u8 = (!cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x416dd2); f_0049e7a0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00416de0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x416de0); }
 let mut pc: u32 = 0x416de0;
 loop { match pc {
 0x416de0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d1a66u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.sub32(cpu.esi, cpu.ebp); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x416e36; continue; }
  pc = 0x416e06; continue;
 }
 0x416e06 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if cpu.zf { pc = 0x416e29; continue; }
  pc = 0x416e0c; continue;
 }
 0x416e0c => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v = 0x49a0c0u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x416e20); f_004c21c2(cpu);
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x416e26); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x416e29; continue;
 }
 0x416e29 => {
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  pc = 0x416f5d; continue;
 }
 0x416e36 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { cpu.sub32(cpu.edi, cpu.ebp); }
  { let v: u32 = cpu.edi; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x416e87; continue; }
  pc = 0x416e43; continue;
 }
 0x416e43 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.esi.wrapping_mul(4)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x416e50); f_004c2090(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  { let v: u32 = cpu.ebp; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x416e7e; continue; }
  pc = 0x416e5f; continue;
 }
 0x416e5f => {
  { let v = 0x49a0c0u32; cpu.push(v); }
  { let v = 0x4add40u32; cpu.push(v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax); cpu.edi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x416e77); f_004c2140(cpu);
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x416f5d; continue;
 }
 0x416e7e => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x416f5d; continue;
 }
 0x416e87 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x416e91; continue; }
  pc = 0x416e8e; continue;
 }
 0x416e8e => {
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  pc = 0x416e91; continue;
 }
 0x416e91 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.esi.wrapping_mul(4)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x416ea1); f_004c2090(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  { let v: u32 = 0x1u32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x416ecc; continue; }
  pc = 0x416eb4; continue;
 }
 0x416eb4 => {
  { let v = 0x49a0c0u32; cpu.push(v); }
  { let v = 0x4add40u32; cpu.push(v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax); cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x416ecc); f_004c2140(cpu);
  pc = 0x416ecc; continue;
 }
 0x416ecc => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x416f3c; continue; }
  pc = 0x416ee3; continue;
 }
 0x416ee3 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.ebp = v; }
  { let v: u32 = cpu.ebp; cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ebp.wrapping_mul(1))); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  if !cpu.sf { pc = 0x416f25; continue; }
  pc = 0x416f05; continue;
 }
 0x416f05 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x416f25; continue; }
  pc = 0x416f09; continue;
 }
 0x416f09 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x416f18; continue; }
  pc = 0x416f0f; continue;
 }
 0x416f0f => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x416f15); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x416f18; continue;
 }
 0x416f18 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x416f1e); f_004c2085(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x416f25; continue;
 }
 0x416f25 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.ebp.wrapping_mul(1))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x416ee3; continue; }
  pc = 0x416f3c; continue;
 }
 0x416f3c => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x416f5d; continue; }
  pc = 0x416f40; continue;
 }
 0x416f40 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.edi); cpu.esi = v; }
  { let v = 0x49a0c0u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x416f54); f_004c21c2(cpu);
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x416f5a); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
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
pub fn f_00416f80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x416f80); }
 let mut pc: u32 = 0x416f80;
 loop { match pc {
 0x416f80 => {
  cpu.push(0x416f85); f_00416f90(cpu);
  pc = 0x416fc0; continue;
 }
 0x416fc0 => {
  { let v = 0x416fd0u32; cpu.push(v); }
  cpu.push(0x416fca); f_004c1bee(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00416f90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x416f90); }
 let mut pc: u32 = 0x416f90;
 loop { match pc {
 0x416f90 => {
  { let v = 0x28u32; cpu.push(v); }
  { let v = 0x416ff0u32; cpu.push(v); }
  { let v = 0x501cc8u32; cpu.push(v); }
  { let v = 0x4e06a0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x4e0908u32; cpu.push(v); }
  { let v: u32 = 0x501c98u32; cpu.ecx = v; }
  cpu.push(0x416fb2); f_004242c0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00416fd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x416fd0); }
 let mut pc: u32 = 0x416fd0;
 loop { match pc {
 0x416fd0 => {
  { let v: u8 = cpu.r8(0x501c90u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x416fee; continue; }
  pc = 0x416fdc; continue;
 }
 0x416fdc => {
  { let v: u8 = (cpu.ecx as u8) | (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x501c90u32, v); }
  { let v: u32 = 0x501c98u32; cpu.ecx = v; }
  pc = 0x4243d0; continue;
 }
 0x416fee => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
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
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00416ff0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x416ff0); }
 let mut pc: u32 = 0x416ff0;
 loop { match pc {
 0x416ff0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d1a7bu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x28u32; cpu.push(v); }
  cpu.push(0x41700d); f_00424780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x417036; continue; }
  pc = 0x417020; continue;
 }
 0x417020 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x417027); f_00417060(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x417036 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00417050(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x417050); }
 let mut pc: u32 = 0x417050;
 loop { match pc {
 0x417050 => {
  { let v: u32 = 0x501c98u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00417060(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x417060); }
 let mut pc: u32 = 0x417060;
 loop { match pc {
 0x417060 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d1ab0u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x417087); f_00412990(cpu);
  { let v: u32 = 0x4e092cu32; cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.ebx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x4d55b4u32; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x4170f1; continue; }
  pc = 0x4170a1; continue;
 }
 0x4170a1 => {
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x4170be); f_00441d00(cpu);
  { let v: u32 = 0x4e092cu32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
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
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  pc = 0x41710d; continue;
 }
 0x4170f1 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x4170fe); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x41710d; continue;
 }
 0x41710d => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x417123); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x4e091cu32; cpu.push(v); }
  { let v: u8 = 0x2u8; cpu.w8(0x30u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x41713b); f_004a0f20(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x4172d2; continue; }
  pc = 0x417148; continue;
 }
 0x417148 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.esi)), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x4172d2; continue; }
  pc = 0x417150; continue;
 }
 0x417150 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if !cpu.zf { pc = 0x4171a3; continue; }
  pc = 0x417158; continue;
 }
 0x417158 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x417174); f_00441d00(cpu);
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
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x417239; continue;
 }
 0x4171a3 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x41723d; continue; }
  pc = 0x4171ab; continue;
 }
 0x4171ab => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x4171b4); f_00441c70(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x4171f3; continue; }
  pc = 0x4171be; continue;
 }
 0x4171be => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { cpu.sub32(cpu.esi, cpu.ecx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x4171f3; continue; }
  pc = 0x4171c7; continue;
 }
 0x4171c7 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub8((cpu.ecx as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x4171e5; continue; }
  pc = 0x4171d3; continue;
 }
 0x4171d3 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.sub8((cpu.ecx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x4171d3; continue; }
  pc = 0x4171e5; continue;
 }
 0x4171e5 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)).wrapping_sub(cpu.edi); cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x41723d; continue;
 }
 0x4171f3 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x41720f); f_00441d00(cpu);
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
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
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x417239; continue;
 }
 0x417239 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  pc = 0x41723d; continue;
 }
 0x41723d => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x41724a; continue; }
  pc = 0x417245; continue;
 }
 0x417245 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  pc = 0x41724c; continue;
 }
 0x41724a => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x41724c; continue;
 }
 0x41724c => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.eax); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x417282; continue; }
  pc = 0x417253; continue;
 }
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
 0x4172d2 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  cpu.push(0x4172e6); f_004053c0(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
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
pub fn f_00417360(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x417360); }
 let mut pc: u32 = 0x417360;
 loop { match pc {
 0x417360 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x9b21e0u32); cpu.push(0x41736f); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00417365(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x417365); }
 let mut pc: u32 = 0x417365;
 loop { match pc {
 0x417365 => {
  { let v: u8 = cpu.or8(cpu.r8(0x15ff5211u32.wrapping_add(cpu.ebx)), (cpu.ecx as u8)); cpu.w8(0x15ff5211u32.wrapping_add(cpu.ebx), v); }
  if { cpu.ecx = cpu.ecx.wrapping_sub(1); cpu.ecx != 0 && !cpu.zf } { pc = 0x41738e; continue; }
  pc = 0x41736d; continue;
 }
 0x41736d => {
  {  }
  { let v: u8 = cpu.r8(0xffffffc2u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.ebx as u8)); cpu.w8(0xffffffc2u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = (cpu.eax as u8) | 0x0u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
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
 0x41738e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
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
pub fn f_00417367(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x417367); }
 let mut pc: u32 = 0x417367;
 loop { match pc {
 0x417367 => {
  { let v: u32 = cpu.adc32(cpu.r32(0xffffffffu32.wrapping_add(cpu.edx)), cpu.edx); cpu.w32(0xffffffffu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.adc32(cpu.eax, 0x9b21e0u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004173b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4173b0); }
 let mut pc: u32 = 0x4173b0;
 loop { match pc {
 0x4173b0 => {
  cpu.push(0x4173b5); f_004173c0(cpu);
  pc = 0x4173f0; continue;
 }
 0x4173f0 => {
  { let v = 0x417400u32; cpu.push(v); }
  cpu.push(0x4173fa); f_004c1bee(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004173c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4173c0); }
 let mut pc: u32 = 0x4173c0;
 loop { match pc {
 0x4173c0 => {
  { let v = 0x4e09a4u32; cpu.push(v); }
  { let v = 0x4e0994u32; cpu.push(v); }
  { let v = 0x4de7a8u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4e0988u32; cpu.push(v); }
  { let v: u32 = 0x501f88u32; cpu.ecx = v; }
  cpu.push(0x4173e0); f_004360b0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00417400(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x417400); }
 let mut pc: u32 = 0x417400;
 loop { match pc {
 0x417400 => {
  { let v: u32 = 0x501f88u32; cpu.ecx = v; }
  f_00436830(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00417410(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x417410); }
 let mut pc: u32 = 0x417410;
 loop { match pc {
 0x417410 => {
  cpu.push(0x417415); f_00417420(cpu);
  pc = 0x417450; continue;
 }
 0x417450 => {
  { let v = 0x417460u32; cpu.push(v); }
  cpu.push(0x41745a); f_004c1bee(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00417420(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x417420); }
 let mut pc: u32 = 0x417420;
 loop { match pc {
 0x417420 => {
  { let v = 0x4e09e4u32; cpu.push(v); }
  { let v = 0x4e09d0u32; cpu.push(v); }
  { let v = 0x4de7a8u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4e09c0u32; cpu.push(v); }
  { let v: u32 = 0x501dc8u32; cpu.ecx = v; }
  cpu.push(0x417440); f_004360b0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00417460(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x417460); }
 let mut pc: u32 = 0x417460;
 loop { match pc {
 0x417460 => {
  { let v: u32 = 0x501dc8u32; cpu.ecx = v; }
  f_00436830(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00417470(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x417470); }
 let mut pc: u32 = 0x417470;
 loop { match pc {
 0x417470 => {
  cpu.push(0x417475); f_00417480(cpu);
  pc = 0x4174b0; continue;
 }
 0x4174b0 => {
  { let v = 0x4174c0u32; cpu.push(v); }
  cpu.push(0x4174ba); f_004c1bee(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00417480(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x417480); }
 let mut pc: u32 = 0x417480;
 loop { match pc {
 0x417480 => {
  { let v = 0x4e0a50u32; cpu.push(v); }
  { let v = 0x4e0a40u32; cpu.push(v); }
  { let v = 0x4de7a8u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4e0a34u32; cpu.push(v); }
  { let v: u32 = 0x501eb8u32; cpu.ecx = v; }
  cpu.push(0x4174a0); f_004360b0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004174c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4174c0); }
 let mut pc: u32 = 0x4174c0;
 loop { match pc {
 0x4174c0 => {
  { let v: u32 = 0x501eb8u32; cpu.ecx = v; }
  f_00436830(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004174d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4174d0); }
 let mut pc: u32 = 0x4174d0;
 loop { match pc {
 0x4174d0 => {
  cpu.push(0x4174d5); f_004174e0(cpu);
  pc = 0x417510; continue;
 }
 0x417510 => {
  { let v = 0x417520u32; cpu.push(v); }
  cpu.push(0x41751a); f_004c1bee(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004174e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4174e0); }
 let mut pc: u32 = 0x4174e0;
 loop { match pc {
 0x4174e0 => {
  { let v = 0x4e0a88u32; cpu.push(v); }
  { let v = 0x4e0a7cu32; cpu.push(v); }
  { let v = 0x4de7a8u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4e0a6cu32; cpu.push(v); }
  { let v: u32 = 0x501d28u32; cpu.ecx = v; }
  cpu.push(0x417500); f_004360b0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00417520(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x417520); }
 let mut pc: u32 = 0x417520;
 loop { match pc {
 0x417520 => {
  { let v: u32 = 0x501d28u32; cpu.ecx = v; }
  f_00436830(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00417530(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x417530); }
 let mut pc: u32 = 0x417530;
 loop { match pc {
 0x417530 => {
  cpu.push(0x417535); f_00417540(cpu);
  pc = 0x417570; continue;
 }
 0x417570 => {
  { let v = 0x417580u32; cpu.push(v); }
  cpu.push(0x41757a); f_004c1bee(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00417540(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x417540); }
 let mut pc: u32 = 0x417540;
 loop { match pc {
 0x417540 => {
  { let v = 0x4e0ad0u32; cpu.push(v); }
  { let v = 0x4e0ac4u32; cpu.push(v); }
  { let v = 0x4de6b4u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4e0abcu32; cpu.push(v); }
  { let v: u32 = 0x501cd8u32; cpu.ecx = v; }
  cpu.push(0x417560); f_004360b0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00417580(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x417580); }
 let mut pc: u32 = 0x417580;
 loop { match pc {
 0x417580 => {
  { let v: u32 = 0x501cd8u32; cpu.ecx = v; }
  f_00436830(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00417590(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x417590); }
 let mut pc: u32 = 0x417590;
 loop { match pc {
 0x417590 => {
  cpu.push(0x417595); f_004175a0(cpu);
  pc = 0x4175d0; continue;
 }
 0x4175d0 => {
  { let v = 0x4175e0u32; cpu.push(v); }
  cpu.push(0x4175da); f_004c1bee(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004175a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4175a0); }
 let mut pc: u32 = 0x4175a0;
 loop { match pc {
 0x4175a0 => {
  { let v = 0x4e0b1cu32; cpu.push(v); }
  { let v = 0x4de9d4u32; cpu.push(v); }
  { let v = 0x4de6b4u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4e0b08u32; cpu.push(v); }
  { let v: u32 = 0x501e18u32; cpu.ecx = v; }
  cpu.push(0x4175c0); f_004360b0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004175e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4175e0); }
 let mut pc: u32 = 0x4175e0;
 loop { match pc {
 0x4175e0 => {
  { let v: u32 = 0x501e18u32; cpu.ecx = v; }
  f_00436830(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004175f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4175f0); }
 let mut pc: u32 = 0x4175f0;
 loop { match pc {
 0x4175f0 => {
  cpu.push(0x4175f5); f_00417600(cpu);
  pc = 0x417630; continue;
 }
 0x417630 => {
  { let v = 0x417640u32; cpu.push(v); }
  cpu.push(0x41763a); f_004c1bee(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00417600(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x417600); }
 let mut pc: u32 = 0x417600;
 loop { match pc {
 0x417600 => {
  { let v = 0x4e0b60u32; cpu.push(v); }
  { let v = 0x4de9d4u32; cpu.push(v); }
  { let v = 0x4de6b4u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4e0b44u32; cpu.push(v); }
  { let v: u32 = 0x501f38u32; cpu.ecx = v; }
  cpu.push(0x417620); f_004360b0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00417640(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x417640); }
 let mut pc: u32 = 0x417640;
 loop { match pc {
 0x417640 => {
  { let v: u32 = 0x501f38u32; cpu.ecx = v; }
  f_00436830(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00417650(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x417650); }
 let mut pc: u32 = 0x417650;
 loop { match pc {
 0x417650 => {
  cpu.push(0x417655); f_00417660(cpu);
  pc = 0x417690; continue;
 }
 0x417690 => {
  { let v = 0x4176a0u32; cpu.push(v); }
  cpu.push(0x41769a); f_004c1bee(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00417660(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x417660); }
 let mut pc: u32 = 0x417660;
 loop { match pc {
 0x417660 => {
  { let v = 0x4e0b9cu32; cpu.push(v); }
  { let v = 0x4de9d4u32; cpu.push(v); }
  { let v = 0x4de6b4u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4e0b8cu32; cpu.push(v); }
  { let v: u32 = 0x501e68u32; cpu.ecx = v; }
  cpu.push(0x417680); f_004360b0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004176a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4176a0); }
 let mut pc: u32 = 0x4176a0;
 loop { match pc {
 0x4176a0 => {
  { let v: u32 = 0x501e68u32; cpu.ecx = v; }
  f_00436830(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004176b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4176b0); }
 let mut pc: u32 = 0x4176b0;
 loop { match pc {
 0x4176b0 => {
  cpu.push(0x4176b5); f_004176c0(cpu);
  pc = 0x4176f0; continue;
 }
 0x4176f0 => {
  { let v = 0x417700u32; cpu.push(v); }
  cpu.push(0x4176fa); f_004c1bee(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004176c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4176c0); }
 let mut pc: u32 = 0x4176c0;
 loop { match pc {
 0x4176c0 => {
  { let v = 0x4e0bd4u32; cpu.push(v); }
  { let v = 0x4de9d4u32; cpu.push(v); }
  { let v = 0x4de6b4u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4e0bbcu32; cpu.push(v); }
  { let v: u32 = 0x501d78u32; cpu.ecx = v; }
  cpu.push(0x4176e0); f_004360b0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00417700(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x417700); }
 let mut pc: u32 = 0x417700;
 loop { match pc {
 0x417700 => {
  { let v: u32 = 0x501d78u32; cpu.ecx = v; }
  f_00436830(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00417710(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x417710); }
 let mut pc: u32 = 0x417710;
 loop { match pc {
 0x417710 => {
  cpu.push(0x417715); f_00417720(cpu);
  pc = 0x417750; continue;
 }
 0x417750 => {
  { let v = 0x417760u32; cpu.push(v); }
  cpu.push(0x41775a); f_004c1bee(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00417720(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x417720); }
 let mut pc: u32 = 0x417720;
 loop { match pc {
 0x417720 => {
  { let v = 0x1acu32; cpu.push(v); }
  { let v = 0x417780u32; cpu.push(v); }
  { let v = 0x4e0938u32; cpu.push(v); }
  { let v = 0x4e0c08u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x4e0bfcu32; cpu.push(v); }
  { let v: u32 = 0x501f08u32; cpu.ecx = v; }
  cpu.push(0x417745); f_004242c0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00417760(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x417760); }
 let mut pc: u32 = 0x417760;
 loop { match pc {
 0x417760 => {
  { let v: u8 = cpu.r8(0x501cd0u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x41777e; continue; }
  pc = 0x41776c; continue;
 }
 0x41776c => {
  { let v: u8 = (cpu.ecx as u8) | (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x501cd0u32, v); }
  { let v: u32 = 0x501f08u32; cpu.ecx = v; }
  pc = 0x4243d0; continue;
 }
 0x41777e => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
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
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00417780(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x417780); }
 let mut pc: u32 = 0x417780;
 loop { match pc {
 0x417780 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d1acbu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x1acu32; cpu.push(v); }
  cpu.push(0x4177a0); f_00424780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x4177c9; continue; }
  pc = 0x4177b3; continue;
 }
 0x4177b3 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x4177ba); f_004177f0(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4177c9 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004177e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4177e0); }
 let mut pc: u32 = 0x4177e0;
 loop { match pc {
 0x4177e0 => {
  { let v: u32 = 0x501f08u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004177f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4177f0); }
 let mut pc: u32 = 0x4177f0;
 loop { match pc {
 0x4177f0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x4177f8); f_004b07f0(cpu);
  { let v: u32 = 0x170u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x4d5604u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x180u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x184u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x188u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x18cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0xbf800000u32; cpu.ecx = v; }
  { let v: u32 = 0x4d55c4u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x190u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x1a4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x1a8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x194u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x198u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.edx); }
  if cpu.zf { pc = 0x41789c; continue; }
  pc = 0x41785a; continue;
 }
 0x41785a => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if !cpu.zf { pc = 0x41787c; continue; }
  pc = 0x417862; continue;
 }
 0x417862 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  if !cpu.zf { pc = 0x417876; continue; }
  pc = 0x41786b; continue;
 }
 0x41786b => {
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x417876 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x41787c; continue;
 }
 0x41787c => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41789c => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00417845(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x417845); }
 let mut pc: u32 = 0x417845;
 loop { match pc {
 0x417845 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x194u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x198u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.edx); }
  if cpu.zf { pc = 0x41789c; continue; }
  pc = 0x41785a; continue;
 }
 0x41785a => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if !cpu.zf { pc = 0x41787c; continue; }
  pc = 0x417862; continue;
 }
 0x417862 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  if !cpu.zf { pc = 0x417876; continue; }
  pc = 0x41786b; continue;
 }
 0x41786b => {
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x417876 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x41787c; continue;
 }
 0x41787c => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41789c => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004178a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4178a0); }
 let mut pc: u32 = 0x4178a0;
 loop { match pc {
 0x4178a0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x4178a8); f_004178c0(cpu);
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.esp)), 0x1u8); }
  if cpu.zf { pc = 0x4178b8; continue; }
  pc = 0x4178af; continue;
 }
 0x4178af => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4178b5); f_004247c0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x4178b8; continue;
 }
 0x4178b8 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004178c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4178c0); }
 let mut pc: u32 = 0x4178c0;
 loop { match pc {
 0x4178c0 => {
  { let v: u32 = cpu.r32(0x17cu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = 0x170u32.wrapping_add(cpu.ecx); cpu.eax = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  { let v: u32 = 0x4d5344u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if cpu.zf { pc = 0x417916; continue; }
  pc = 0x4178d6; continue;
 }
 0x4178d6 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if !cpu.zf { pc = 0x4178f6; continue; }
  pc = 0x4178de; continue;
 }
 0x4178de => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  if !cpu.zf { pc = 0x4178f0; continue; }
  pc = 0x4178e7; continue;
 }
 0x4178e7 => {
  { let v: u32 = 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  pc = 0x41790e; continue;
 }
 0x4178f0 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  pc = 0x4178f6; continue;
 }
 0x4178f6 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x41790e; continue;
 }
 0x41790e => {
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x417916; continue;
 }
 0x417916 => {
  f_004b0890(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00417920(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x417920); }
 let mut pc: u32 = 0x417920;
 loop { match pc {
 0x417920 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  if cpu.zf { pc = 0x417962; continue; }
  pc = 0x417935; continue;
 }
 0x417935 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x417962; continue; }
  pc = 0x41793c; continue;
 }
 0x41793c => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x41794e; continue; }
  pc = 0x417940; continue;
 }
 0x417940 => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41794b); f_0042d340(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x41794e; continue;
 }
 0x41794e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x417956); f_004339b0(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x180u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x417962 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x41796e); f_00436fd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x180u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00417972(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x417972); }
 let mut pc: u32 = 0x417972;
 loop { match pc {
 0x417972 => {
  { let v: u8 = cpu.ror8(cpu.r8(0x18087u32.wrapping_add(cpu.ecx)), 0u32); cpu.w8(0x18087u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00417980(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x417980); }
 let mut pc: u32 = 0x417980;
 loop { match pc {
 0x417980 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  if cpu.zf { pc = 0x4179c2; continue; }
  pc = 0x417995; continue;
 }
 0x417995 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x4179c2; continue; }
  pc = 0x41799c; continue;
 }
 0x41799c => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x4179ae; continue; }
  pc = 0x4179a0; continue;
 }
 0x4179a0 => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4179ab); f_0042d340(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x4179ae; continue;
 }
 0x4179ae => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4179b6); f_004339b0(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x184u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x4179c2 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4179ce); f_00436fd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x184u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004179e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4179e0); }
 let mut pc: u32 = 0x4179e0;
 loop { match pc {
 0x4179e0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d1ae8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebp); }
  if cpu.zf { pc = 0x417a32; continue; }
  pc = 0x417a08; continue;
 }
 0x417a08 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x417a32; continue; }
  pc = 0x417a14; continue;
 }
 0x417a14 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x417a26; continue; }
  pc = 0x417a18; continue;
 }
 0x417a18 => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x417a23); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x417a26; continue;
 }
 0x417a26 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x417a2e); f_00433730(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x417a47; continue;
 }
 0x417a32 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x417a3f); f_00436fd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x500a98u32; cpu.esi = v; }
  pc = 0x417a47; continue;
 }
 0x417a47 => {
  { cpu.sub32(cpu.esi, cpu.ebp); }
  { let v: u32 = cpu.ebp; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x417a9a; continue; }
  pc = 0x417a4f; continue;
 }
 0x417a4f => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x417a6c); f_00441d00(cpu);
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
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
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  pc = 0x417ab7; continue;
 }
 0x417a9a => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x417aa7); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x417ab7; continue;
 }
 0x417ab7 => {
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = 0x9b0e50u32; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x417aca); f_00499090(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x1a4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x417b0d; continue; }
  pc = 0x417ae0; continue;
 }
 0x417ae0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebp); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x417b0d; continue; }
  pc = 0x417af1; continue;
 }
 0x417af1 => {
  { cpu.sub32(cpu.esi, cpu.ebp); }
  if cpu.zf { pc = 0x417b0d; continue; }
  pc = 0x417af5; continue;
 }
 0x417af5 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if cpu.zf { pc = 0x417b04; continue; }
  pc = 0x417afb; continue;
 }
 0x417afb => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x417b01); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x417b04; continue;
 }
 0x417b04 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x417b0a); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x417b0d; continue;
 }
 0x417b0d => {
  { let v: u32 = cpu.r32(0x150u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8) | 0x8u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x150u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00417b30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x417b30); }
 let mut pc: u32 = 0x417b30;
 loop { match pc {
 0x417b30 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d1b08u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebp); }
  if cpu.zf { pc = 0x417b82; continue; }
  pc = 0x417b58; continue;
 }
 0x417b58 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x417b82; continue; }
  pc = 0x417b64; continue;
 }
 0x417b64 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x417b76; continue; }
  pc = 0x417b68; continue;
 }
 0x417b68 => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x417b73); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x417b76; continue;
 }
 0x417b76 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x417b7e); f_00433730(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x417b97; continue;
 }
 0x417b82 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x417b8f); f_00436fd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x500a98u32; cpu.esi = v; }
  pc = 0x417b97; continue;
 }
 0x417b97 => {
  { cpu.sub32(cpu.esi, cpu.ebp); }
  { let v: u32 = cpu.ebp; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x417bea; continue; }
  pc = 0x417b9f; continue;
 }
 0x417b9f => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x417bbc); f_00441d00(cpu);
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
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
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  pc = 0x417c07; continue;
 }
 0x417bea => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x417bf7); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x417c07; continue;
 }
 0x417c07 => {
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = 0x9b0e50u32; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x417c1a); f_00499090(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x1a4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x417c5d; continue; }
  pc = 0x417c30; continue;
 }
 0x417c30 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebp); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x417c5d; continue; }
  pc = 0x417c41; continue;
 }
 0x417c41 => {
  { cpu.sub32(cpu.esi, cpu.ebp); }
  if cpu.zf { pc = 0x417c5d; continue; }
  pc = 0x417c45; continue;
 }
 0x417c45 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if cpu.zf { pc = 0x417c54; continue; }
  pc = 0x417c4b; continue;
 }
 0x417c4b => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x417c51); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x417c54; continue;
 }
 0x417c54 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x417c5a); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x417c5d; continue;
 }
 0x417c5d => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00417c80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x417c80); }
 let mut pc: u32 = 0x417c80;
 loop { match pc {
 0x417c80 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d1b28u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebp); }
  if cpu.zf { pc = 0x417cd2; continue; }
  pc = 0x417ca8; continue;
 }
 0x417ca8 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x417cd2; continue; }
  pc = 0x417cb4; continue;
 }
 0x417cb4 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x417cc6; continue; }
  pc = 0x417cb8; continue;
 }
 0x417cb8 => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x417cc3); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x417cc6; continue;
 }
 0x417cc6 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x417cce); f_00433730(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x417ce7; continue;
 }
 0x417cd2 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x417cdf); f_00436fd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x500a98u32; cpu.esi = v; }
  pc = 0x417ce7; continue;
 }
 0x417ce7 => {
  { cpu.sub32(cpu.esi, cpu.ebp); }
  { let v: u32 = cpu.ebp; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x417d3a; continue; }
  pc = 0x417cef; continue;
 }
 0x417cef => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x417d0c); f_00441d00(cpu);
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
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
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  pc = 0x417d57; continue;
 }
 0x417d3a => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x417d47); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x417d57; continue;
 }
 0x417d57 => {
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = 0x9b0e50u32; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x417d6a); f_00499090(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x1a8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x417dad; continue; }
  pc = 0x417d80; continue;
 }
 0x417d80 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebp); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x417dad; continue; }
  pc = 0x417d91; continue;
 }
 0x417d91 => {
  { cpu.sub32(cpu.esi, cpu.ebp); }
  if cpu.zf { pc = 0x417dad; continue; }
  pc = 0x417d95; continue;
 }
 0x417d95 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if cpu.zf { pc = 0x417da4; continue; }
  pc = 0x417d9b; continue;
 }
 0x417d9b => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x417da1); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x417da4; continue;
 }
 0x417da4 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x417daa); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x417dad; continue;
 }
 0x417dad => {
  { let v: u32 = cpu.r32(0x150u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8) | 0x8u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x150u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00417dd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x417dd0); }
 let mut pc: u32 = 0x417dd0;
 loop { match pc {
 0x417dd0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d1b48u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebp); }
  if cpu.zf { pc = 0x417e22; continue; }
  pc = 0x417df8; continue;
 }
 0x417df8 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x417e22; continue; }
  pc = 0x417e04; continue;
 }
 0x417e04 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x417e16; continue; }
  pc = 0x417e08; continue;
 }
 0x417e08 => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x417e13); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x417e16; continue;
 }
 0x417e16 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x417e1e); f_00433730(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x417e37; continue;
 }
 0x417e22 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x417e2f); f_00436fd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x500a98u32; cpu.esi = v; }
  pc = 0x417e37; continue;
 }
 0x417e37 => {
  { cpu.sub32(cpu.esi, cpu.ebp); }
  { let v: u32 = cpu.ebp; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x417e8a; continue; }
  pc = 0x417e3f; continue;
 }
 0x417e3f => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x417e5c); f_00441d00(cpu);
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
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
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  pc = 0x417ea7; continue;
 }
 0x417e8a => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x417e97); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x417ea7; continue;
 }
 0x417ea7 => {
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = 0x9b0e50u32; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x417eba); f_00499090(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x1a8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x417efd; continue; }
  pc = 0x417ed0; continue;
 }
 0x417ed0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebp); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x417efd; continue; }
  pc = 0x417ee1; continue;
 }
 0x417ee1 => {
  { cpu.sub32(cpu.esi, cpu.ebp); }
  if cpu.zf { pc = 0x417efd; continue; }
  pc = 0x417ee5; continue;
 }
 0x417ee5 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if cpu.zf { pc = 0x417ef4; continue; }
  pc = 0x417eeb; continue;
 }
 0x417eeb => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x417ef1); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x417ef4; continue;
 }
 0x417ef4 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x417efa); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x417efd; continue;
 }
 0x417efd => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00417f20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x417f20); }
 let mut pc: u32 = 0x417f20;
 loop { match pc {
 0x417f20 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d1b68u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x417f55); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if cpu.zf { pc = 0x417f97; continue; }
  pc = 0x417f6d; continue;
 }
 0x417f6d => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x417f97; continue; }
  pc = 0x417f79; continue;
 }
 0x417f79 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x417f8b; continue; }
  pc = 0x417f7d; continue;
 }
 0x417f7d => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x417f88); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x417f8b; continue;
 }
 0x417f8b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x417f93); f_00433730(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x417fac; continue;
 }
 0x417f97 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x417fa4); f_00436fd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x500a98u32; cpu.esi = v; }
  pc = 0x417fac; continue;
 }
 0x417fac => {
  { cpu.sub32(cpu.esi, cpu.edi); }
  if !cpu.zf { pc = 0x417fd1; continue; }
  pc = 0x417fb0; continue;
 }
 0x417fb0 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x417fbc); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x418074; continue;
 }
 0x417fd1 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x41802a; continue; }
  pc = 0x417fd9; continue;
 }
 0x417fd9 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x418074; continue; }
  pc = 0x417fe1; continue;
 }
 0x417fe1 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x417fea); f_00441c70(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x41802a; continue; }
  pc = 0x417ff4; continue;
 }
 0x417ff4 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { cpu.sub32(cpu.esi, cpu.ecx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x41802a; continue; }
  pc = 0x417ffd; continue;
 }
 0x417ffd => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x41801b; continue; }
  pc = 0x418009; continue;
 }
 0x418009 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x418009; continue; }
  pc = 0x41801b; continue;
 }
 0x41801b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)).wrapping_sub(cpu.edi); cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x418074; continue;
 }
 0x41802a => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x418046); f_00441d00(cpu);
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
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
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  pc = 0x418074; continue;
 }
 0x418074 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x4180ef; continue; }
  pc = 0x41807b; continue;
 }
 0x41807b => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4180ef; continue; }
  pc = 0x418083; continue;
 }
 0x418083 => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if (cpu.sf != cpu.of) { pc = 0x418099; continue; }
  pc = 0x418088; continue;
 }
 0x418088 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  cpu.push(0x418090); f_00418a60(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x418097); f_00433a10(cpu);
  pc = 0x4180af; continue;
 }
 0x418099 => {
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4180a6); f_00436fd0(cpu);
  { let v = cpu.rf32(0x4d5338u32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x4180af; continue;
 }
 0x4180af => {
  { let v = cpu.st(0); cpu.wf32(0x194u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x4180d3; continue; }
  pc = 0x4180bc; continue;
 }
 0x4180bc => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.ecx)), 0x3u32); }
  if (cpu.sf != cpu.of) { pc = 0x4180d3; continue; }
  pc = 0x4180c2; continue;
 }
 0x4180c2 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x3u32; cpu.push(v); }
  cpu.push(0x4180ca); f_00418a60(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x4180d1); f_00433a10(cpu);
  pc = 0x4180e9; continue;
 }
 0x4180d3 => {
  { let v = 0x3u32; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4180e0); f_00436fd0(cpu);
  { let v = cpu.rf32(0x4d5338u32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x4180e9; continue;
 }
 0x4180e9 => {
  { let v = cpu.st(0); cpu.wf32(0x198u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  pc = 0x4180ef; continue;
 }
 0x4180ef => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = 0x4e0c60u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x418100); f_00441910(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x418113; continue; }
  pc = 0x418107; continue;
 }
 0x418107 => {
  { let v: u32 = 0x1u32; cpu.w32(0x190u32.wrapping_add(cpu.ebp), v); }
  pc = 0x41814f; continue;
 }
 0x418113 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = 0x4e0c54u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x418124); f_00441910(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x418137; continue; }
  pc = 0x41812b; continue;
 }
 0x41812b => {
  { let v: u32 = 0x2u32; cpu.w32(0x190u32.wrapping_add(cpu.ebp), v); }
  pc = 0x41814f; continue;
 }
 0x418137 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4e0c30u32; cpu.push(v); }
  { let v = 0x4e0c10u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x41814c); f_00424880(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x41814f; continue;
 }
 0x41814f => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x41818c; continue; }
  pc = 0x41815f; continue;
 }
 0x41815f => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x41818c; continue; }
  pc = 0x418170; continue;
 }
 0x418170 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x41818c; continue; }
  pc = 0x418174; continue;
 }
 0x418174 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x418183; continue; }
  pc = 0x41817a; continue;
 }
 0x41817a => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x418180); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x418183; continue;
 }
 0x418183 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x418189); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x41818c; continue;
 }
 0x41818c => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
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
pub fn f_004181b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4181b0); }
 let mut pc: u32 = 0x4181b0;
 loop { match pc {
 0x4181b0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  if cpu.zf { pc = 0x4181f2; continue; }
  pc = 0x4181c5; continue;
 }
 0x4181c5 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x4181f2; continue; }
  pc = 0x4181cc; continue;
 }
 0x4181cc => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x4181de; continue; }
  pc = 0x4181d0; continue;
 }
 0x4181d0 => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4181db); f_0042d340(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x4181de; continue;
 }
 0x4181de => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4181e6); f_004339b0(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x188u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x4181f2 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4181fe); f_00436fd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x188u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00418210(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x418210); }
 let mut pc: u32 = 0x418210;
 loop { match pc {
 0x418210 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  if cpu.zf { pc = 0x418252; continue; }
  pc = 0x418225; continue;
 }
 0x418225 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x418252; continue; }
  pc = 0x41822c; continue;
 }
 0x41822c => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x41823e; continue; }
  pc = 0x418230; continue;
 }
 0x418230 => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41823b); f_0042d340(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x41823e; continue;
 }
 0x41823e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x418246); f_004339b0(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x18cu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x418252 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x41825e); f_00436fd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18cu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00418270(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x418270); }
 let mut pc: u32 = 0x418270;
 loop { match pc {
 0x418270 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x14u32); cpu.esp = v; }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x4d5338u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = 0x3f800000u32; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x3f800000u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x3f800000u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x3f800000u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if !cpu.zf { pc = 0x4185d5; continue; }
  pc = 0x4182ab; continue;
 }
 0x4182ab => {
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x19cu32.wrapping_add(cpu.esi)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if !cpu.zf { pc = 0x4182c8; continue; }
  pc = 0x4182bc; continue;
 }
 0x4182bc => {
  { let v = (cpu.r32(0x9b2168u32) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf32(0x1a0u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  pc = 0x4182c8; continue;
 }
 0x4182c8 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x19cu32.wrapping_add(cpu.esi), v); }
  { let v = (cpu.r32(0x9b2168u32) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x1a0u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x4d5608u32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x4d53e8u32) - cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.esp), v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x4d5338u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x418305; continue; }
  pc = 0x4182fb; continue;
 }
 0x4182fb => {
  { let v: u32 = 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  pc = 0x41831e; continue;
 }
 0x418305 => {
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x4d53e8u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x41831e; continue; }
  pc = 0x418316; continue;
 }
 0x418316 => {
  { let v: u32 = 0x3f800000u32; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  pc = 0x41831e; continue;
 }
 0x41831e => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x1a4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x4185b1; continue; }
  pc = 0x418344; continue;
 }
 0x418344 => {
  { cpu.and8(cpu.r8(0x150u32.wrapping_add(cpu.esi)), 0x8u8); }
  { let v: u32 = cpu.r32(0x190u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  if cpu.zf { pc = 0x418473; continue; }
  pc = 0x418357; continue;
 }
 0x418357 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if cpu.zf { pc = 0x4183f5; continue; }
  pc = 0x41835e; continue;
 }
 0x41835e => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4185d5; continue; }
  pc = 0x418365; continue;
 }
 0x418365 => {
  { let v = cpu.rf32(0x4d53e8u32); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x28u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x20u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0x0u32; cpu.push(v); }
  let t = cpu.r32(0xc98794u32); cpu.push(0x418392); cpu.call(t);
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x4d5338u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if !cpu.zf { pc = 0x4185d5; continue; }
  pc = 0x4183aa; continue;
 }
 0x4183aa => {
  { let v: u32 = cpu.r32(0x1a8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4185d5; continue; }
  pc = 0x4183b8; continue;
 }
 0x4183b8 => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0xc98788u32); cpu.push(0x4183c3); cpu.call(t);
  { let v: u32 = cpu.r32(0x1a8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.st(0) * cpu.rf32(0x20u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0x0u32; cpu.push(v); }
  let t = cpu.r32(0xc98794u32); cpu.push(0x4183eb); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x4183f5 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1cu32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  let t = cpu.r32(0xc98794u32); cpu.push(0x418412); cpu.call(t);
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x4d5338u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if !cpu.zf { pc = 0x4185d5; continue; }
  pc = 0x41842a; continue;
 }
 0x41842a => {
  { let v: u32 = cpu.r32(0x1a8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4185d5; continue; }
  pc = 0x418438; continue;
 }
 0x418438 => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0xc98788u32); cpu.push(0x418443); cpu.call(t);
  { let v: u32 = cpu.r32(0x1a8u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.st(0) * cpu.rf32(0x1cu32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  let t = cpu.r32(0xc98794u32); cpu.push(0x418469); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x418473 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if cpu.zf { pc = 0x41851f; continue; }
  pc = 0x41847a; continue;
 }
 0x41847a => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4185d5; continue; }
  pc = 0x418481; continue;
 }
 0x418481 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0) * cpu.rf32(0x20u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = 0x3f800000u32; cpu.push(v); }
  { let v = 0x3f800000u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0x0u32; cpu.push(v); }
  let t = cpu.r32(0xc98790u32); cpu.push(0x4184ae); cpu.call(t);
  { let v = cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x4d5338u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = cpu.esp.wrapping_add(0x24u32); cpu.esp = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if !cpu.zf { pc = 0x4185d5; continue; }
  pc = 0x4184c6; continue;
 }
 0x4184c6 => {
  { let v: u32 = cpu.r32(0x1a8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4185d5; continue; }
  pc = 0x4184d4; continue;
 }
 0x4184d4 => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0xc98788u32); cpu.push(0x4184df); cpu.call(t);
  { let v: u32 = cpu.r32(0x1a8u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.st(0) * cpu.rf32(0x20u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x3f800000u32; cpu.push(v); }
  { let v = 0x3f800000u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0x0u32; cpu.push(v); }
  let t = cpu.r32(0xc98790u32); cpu.push(0x418515); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x24u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x41851f => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1cu32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x3f800000u32; cpu.push(v); }
  { let v = 0x3f800000u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  let t = cpu.r32(0xc98790u32); cpu.push(0x41854a); cpu.call(t);
  { let v = cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x4d5338u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = cpu.esp.wrapping_add(0x24u32); cpu.esp = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if !cpu.zf { pc = 0x4185d5; continue; }
  pc = 0x41855e; continue;
 }
 0x41855e => {
  { let v: u32 = cpu.r32(0x1a8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4185d5; continue; }
  pc = 0x418568; continue;
 }
 0x418568 => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0xc98788u32); cpu.push(0x418573); cpu.call(t);
  { let v: u32 = cpu.r32(0x1a8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.st(0) * cpu.rf32(0x1cu32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x3f800000u32; cpu.push(v); }
  { let v = 0x3f800000u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  let t = cpu.r32(0xc98790u32); cpu.push(0x4185a7); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x24u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x4185b1 => {
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x74u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.st(0) * cpu.rf32(0x1cu32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = 0x3f800000u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x4185d2); f_0049a230(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  pc = 0x4185d5; continue;
 }
 0x4185d5 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004185e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4185e0); }
 let mut pc: u32 = 0x4185e0;
 loop { match pc {
 0x4185e0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d1b88u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x4cu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x180u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.esi | 0xffffffffu32; cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.zf { pc = 0x41863d; continue; }
  pc = 0x41860b; continue;
 }
 0x41860b => {
  { cpu.sub32(cpu.r32(0x188u32.wrapping_add(cpu.ebx)), cpu.esi); }
  if !cpu.zf { pc = 0x418635; continue; }
  pc = 0x418613; continue;
 }
 0x418613 => {
  { cpu.sub32(cpu.r32(0x18cu32.wrapping_add(cpu.ebx)), cpu.esi); }
  if !cpu.zf { pc = 0x418635; continue; }
  pc = 0x41861b; continue;
 }
 0x41861b => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x418622); f_004b0eb0(cpu);
  { let v: u32 = cpu.r32(0x5cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x58u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x418635 => {
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x418762; continue; }
  pc = 0x41863d; continue;
 }
 0x41863d => {
  { let v = (cpu.r32(0xb129b4u32.wrapping_add(cpu.eax.wrapping_mul(4))) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x190u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  if cpu.zf { pc = 0x4186ed; continue; }
  pc = 0x418656; continue;
 }
 0x418656 => {
  { let v: u32 = cpu.r32(0x184u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x418669; continue; }
  pc = 0x418660; continue;
 }
 0x418660 => {
  { let v = (cpu.r32(0xb129b4u32.wrapping_add(cpu.eax.wrapping_mul(4))) as i32 as f64); cpu.fpush(v); }
  pc = 0x418675; continue;
 }
 0x418669 => {
  { let v = cpu.rf32(0x198u32.wrapping_add(cpu.ebx)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x194u32.wrapping_add(cpu.ebx)); cpu.set_st(0, v); }
  pc = 0x418675; continue;
 }
 0x418675 => {
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)) / cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x4d53e8u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x4186b5; continue; }
  pc = 0x41868e; continue;
 }
 0x41868e => {
  { let v: u32 = 0x3f800000u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4186a2); f_00418270(cpu);
  { let v: u32 = cpu.r32(0x5cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x58u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4186b5 => {
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x4d5338u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x4186ce; continue; }
  pc = 0x4186c6; continue;
 }
 0x4186c6 => {
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x4186ce; continue;
 }
 0x4186ce => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4186da); f_00418270(cpu);
  { let v: u32 = cpu.r32(0x5cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x58u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4186ed => {
  { let v: u32 = cpu.r32(0x74u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x80u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xccu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  cpu.push(0x41871b); f_004b0320(cpu);
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  cpu.push(0x418724); f_004c22b8(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df4d4u32; cpu.push(v); }
  cpu.push(0x41872f); f_0043d610(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x54u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x41873c; continue;
 }
 0x41873c => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x418743); f_004a01a0(cpu);
  { let v: u32 = cpu.r32(0xccu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41874f); f_004b03c0(cpu);
  { let v: u32 = cpu.r32(0x5cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x58u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x418762 => {
  { let v: u32 = cpu.r32(0x188u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x4187d8; continue; }
  pc = 0x41876c; continue;
 }
 0x41876c => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x418a48; continue; }
  pc = 0x418774; continue;
 }
 0x418774 => {
  { let v: u32 = cpu.r32(0x74u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x80u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xccu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  cpu.push(0x4187a2); f_004b0320(cpu);
  { let v: u32 = cpu.r32(0x188u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xb12a34u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x380u32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x4187bb); f_004213a0(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4e0c6cu32; cpu.push(v); }
  cpu.push(0x4187c6); f_0043d610(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x4cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  pc = 0x41873c; continue;
 }
 0x4187d8 => {
  { let v: u32 = cpu.r32(0x18cu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.esi); }
  if cpu.zf { pc = 0x418a48; continue; }
  pc = 0x4187e6; continue;
 }
 0x4187e6 => {
  { let v: u32 = cpu.r32(0xb06208u32); cpu.eax = v; }
  { let v: u32 = 0x3e8u32; cpu.edi = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.edi; cpu.idiv32(v); }
  { cpu.sub32(cpu.edx, 0x1f4u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x418827; continue; }
  pc = 0x4187fb; continue;
 }
 0x4187fb => {
  { let v: u32 = cpu.r32(0xb12a34u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x380u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41880d); f_004213a0(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x500be0u32; cpu.push(v); }
  cpu.push(0x418818); f_00407000(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x170u32.wrapping_add(cpu.ebx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x418827); f_0040a610(cpu);
  pc = 0x418827; continue;
 }
 0x418827 => {
  { let v: u32 = cpu.r32(0x17cu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x418a48; continue; }
  pc = 0x418835; continue;
 }
 0x418835 => {
  { let v: u32 = cpu.r32(0x84u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0xc98748u32); cpu.push(0x418844); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x17cu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x58u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x80u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if cpu.zf { pc = 0x4188a7; continue; }
  pc = 0x418871; continue;
 }
 0x418871 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4188de; continue; }
  pc = 0x418874; continue;
 }
 0x418874 => {
  { let v = (cpu.r32(0x9b2168u32) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4d53e4u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x5cu32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x1cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x60u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0) * cpu.rf32(0x64u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x24u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x4188de; continue;
 }
 0x4188a7 => {
  { let v = (cpu.r32(0x9b2168u32) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4d53e4u32); cpu.set_st(0, v); }
  { cpu.c2 = false; let v = cpu.st(0).sin(); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x5cu32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x1cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x60u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x64u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x24u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  pc = 0x4188de; continue;
 }
 0x4188de => {
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = 0x34u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0xc987c4u32); cpu.push(0x4188ef); cpu.call(t);
  { let v = cpu.rf32(0x3cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x48u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = cpu.st(0) * cpu.rf32(0x4d53e0u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x48u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x2cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x38u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x4d53dcu32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x44u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x2cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x38u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x30u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x3cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if cpu.zf { pc = 0x41893b; continue; }
  pc = 0x418935; continue;
 }
 0x418935 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  pc = 0x41893b; continue;
 }
 0x41893b => {
  { let v = cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x34u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if cpu.zf { pc = 0x418958; continue; }
  pc = 0x418952; continue;
 }
 0x418952 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  pc = 0x418958; continue;
 }
 0x418958 => {
  { let v: u32 = cpu.r32(0x17cu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0x500a98u32; cpu.edx = v; }
  { let v = cpu.st(0) * cpu.rf32(0x4cu32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { cpu.and32(cpu.edx, cpu.edx); }
  { let v: u32 = cpu.esp; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) * cpu.rf32(0x4d53d8u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x44u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x4189d3; continue; }
  pc = 0x418982; continue;
 }
 0x418982 => {
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x41899c); f_00441d00(cpu);
  { let v: u32 = 0x500a98u32; cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.esi | 0xffffffffu32; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x4189f0; continue;
 }
 0x4189d3 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x4189de); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.edx), v); }
  pc = 0x4189f0; continue;
 }
 0x4189f0 => {
  { let v: u32 = cpu.esi; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x170u32.wrapping_add(cpu.ebx); cpu.esi = v; }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x418a06); f_00418a90(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x74u32); cpu.ecx = v; }
  cpu.push(0x418a10); f_00409e40(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x418a18); f_00418a90(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x68u32); cpu.ecx = v; }
  cpu.push(0x418a22); f_00409e40(cpu);
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = 0x4cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x418a3e); f_00407dd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x28u32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x418a48); f_0049ee80(cpu);
  pc = 0x418a48; continue;
 }
 0x418a48 => {
  { let v: u32 = cpu.r32(0x5cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x58u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00418a60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x418a60); }
 let mut pc: u32 = 0x418a60;
 loop { match pc {
 0x418a60 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x418a71; continue; }
  pc = 0x418a6c; continue;
 }
 0x418a6c => {
  { cpu.sub32(cpu.esi, cpu.r32(0x4u32.wrapping_add(cpu.edi))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x418a80; continue; }
  pc = 0x418a71; continue;
 }
 0x418a71 => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x418a7d); f_0042d340(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x418a80; continue;
 }
 0x418a80 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(8)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = 0xffffffdcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00418a90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x418a90); }
 let mut pc: u32 = 0x418a90;
 loop { match pc {
 0x418a90 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00418aa0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x418aa0); }
 let mut pc: u32 = 0x418aa0;
 loop { match pc {
 0x418aa0 => {
  cpu.push(0x418aa5); f_00418ab0(cpu);
  pc = 0x418ae0; continue;
 }
 0x418ae0 => {
  { let v = 0x418af0u32; cpu.push(v); }
  cpu.push(0x418aea); f_004c1bee(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00418ab0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x418ab0); }
 let mut pc: u32 = 0x418ab0;
 loop { match pc {
 0x418ab0 => {
  { let v = 0x180u32; cpu.push(v); }
  { let v = 0x418b10u32; cpu.push(v); }
  { let v = 0x4e0c70u32; cpu.push(v); }
  { let v = 0x4df63cu32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x4e0c90u32; cpu.push(v); }
  { let v: u32 = 0x501fe0u32; cpu.ecx = v; }
  cpu.push(0x418ad5); f_004242c0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00418af0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x418af0); }
 let mut pc: u32 = 0x418af0;
 loop { match pc {
 0x418af0 => {
  { let v: u8 = cpu.r8(0x501fd8u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x418b0e; continue; }
  pc = 0x418afc; continue;
 }
 0x418afc => {
  { let v: u8 = (cpu.ecx as u8) | (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x501fd8u32, v); }
  { let v: u32 = 0x501fe0u32; cpu.ecx = v; }
  pc = 0x4243d0; continue;
 }
 0x418b0e => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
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
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00418b10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x418b10); }
 let mut pc: u32 = 0x418b10;
 loop { match pc {
 0x418b10 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d1babu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x180u32; cpu.push(v); }
  cpu.push(0x418b30); f_00424780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x418b59; continue; }
  pc = 0x418b43; continue;
 }
 0x418b43 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x418b4a); f_00418b80(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x418b59 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00418b70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x418b70); }
 let mut pc: u32 = 0x418b70;
 loop { match pc {
 0x418b70 => {
  { let v: u32 = 0x501fe0u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00418b80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x418b80); }
 let mut pc: u32 = 0x418b80;
 loop { match pc {
 0x418b80 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d1bd6u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x418ba4); f_0049d320(cpu);
  { let v: u32 = 0x168u32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x418bbd); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x9b2ac8u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x4d560cu32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x418bdc); f_0049e800(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x418be4); f_0049e9c0(cpu);
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x418bed); f_0049f360(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x160u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x16cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x170u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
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
pub fn f_00418c20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x418c20); }
 let mut pc: u32 = 0x418c20;
 loop { match pc {
 0x418c20 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x418c28); f_00418c40(cpu);
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.esp)), 0x1u8); }
  if cpu.zf { pc = 0x418c38; continue; }
  pc = 0x418c2f; continue;
 }
 0x418c2f => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x418c35); f_004247c0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x418c38; continue;
 }
 0x418c38 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00418c40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x418c40); }
 let mut pc: u32 = 0x418c40;
 loop { match pc {
 0x418c40 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d1be8u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x168u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x418c9f; continue; }
  pc = 0x418c70; continue;
 }
 0x418c70 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  if !cpu.sf { pc = 0x418c95; continue; }
  pc = 0x418c79; continue;
 }
 0x418c79 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x418c95; continue; }
  pc = 0x418c7d; continue;
 }
 0x418c7d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x418c8c; continue; }
  pc = 0x418c83; continue;
 }
 0x418c83 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x418c89); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x418c8c; continue;
 }
 0x418c8c => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x418c92); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x418c95; continue;
 }
 0x418c95 => {
  { let v: u32 = 0x0u32; cpu.w32(0x168u32.wrapping_add(cpu.edi), v); }
  pc = 0x418c9f; continue;
 }
 0x418c9f => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x418cae); f_0049d760(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00418cc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x418cc0); }
 let mut pc: u32 = 0x418cc0;
 loop { match pc {
 0x418cc0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d1c08u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.sub32(cpu.ebx, cpu.esi); }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x168u32.wrapping_add(cpu.ecx); cpu.ebp = v; }
  if !cpu.zf { pc = 0x418d0d; continue; }
  pc = 0x418cf0; continue;
 }
 0x418cf0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x418cfa); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.edx), v); }
  pc = 0x418dab; continue;
 }
 0x418d0d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x418d63; continue; }
  pc = 0x418d14; continue;
 }
 0x418d14 => {
  { cpu.sub32(cpu.ebx, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x418dab; continue; }
  pc = 0x418d1c; continue;
 }
 0x418d1c => {
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x418d23); f_00441c70(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if cpu.cf { pc = 0x418d63; continue; }
  pc = 0x418d2c; continue;
 }
 0x418d2c => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { cpu.sub32(cpu.ebx, cpu.ecx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x418d63; continue; }
  pc = 0x418d35; continue;
 }
 0x418d35 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x418d52; continue; }
  pc = 0x418d41; continue;
 }
 0x418d41 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x418d41; continue; }
  pc = 0x418d52; continue;
 }
 0x418d52 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)).wrapping_sub(cpu.edi); cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x418dab; continue;
 }
 0x418d63 => {
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x418d7d); f_00441d00(cpu);
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x418dab; continue;
 }
 0x418dab => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ebx)), 0x40u8); }
  if !cpu.zf { pc = 0x418e81; continue; }
  pc = 0x418db4; continue;
 }
 0x418db4 => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ebx, cpu.esi); }
  if cpu.zf { pc = 0x418e08; continue; }
  pc = 0x418dbd; continue;
 }
 0x418dbd => {
  { let v: u32 = cpu.ebx; cpu.edi = v; }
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
  cpu.push(0x418dda); f_00441d00(cpu);
  { let v: u32 = cpu.ebx; cpu.edi = v; }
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
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x418e25; continue;
 }
 0x418e08 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x30u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x418e15); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x418e25; continue;
 }
 0x418e25 => {
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = 0x9b0e50u32; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x418e38); f_00499090(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x16cu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x418e8b; continue; }
  pc = 0x418e52; continue;
 }
 0x418e52 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.esi); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x418e8b; continue; }
  pc = 0x418e63; continue;
 }
 0x418e63 => {
  { cpu.sub32(cpu.edi, cpu.esi); }
  if cpu.zf { pc = 0x418e8b; continue; }
  pc = 0x418e67; continue;
 }
 0x418e67 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x418e76; continue; }
  pc = 0x418e6d; continue;
 }
 0x418e6d => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x418e73); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x418e76; continue;
 }
 0x418e76 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x418e7c); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x418e8b; continue;
 }
 0x418e81 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x16cu32.wrapping_add(cpu.edx), v); }
  pc = 0x418e8b; continue;
 }
 0x418e8b => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x164u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x170u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = 0x457a0000u32; cpu.w32(0x160u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00418ec0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x418ec0); }
 let mut pc: u32 = 0x418ec0;
 loop { match pc {
 0x418ec0 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = cpu.ebp; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x168u32.wrapping_add(cpu.ebp); cpu.ebx = v; }
  if !cpu.zf { pc = 0x418ef4; continue; }
  pc = 0x418ed9; continue;
 }
 0x418ed9 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x418ee3); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.edx), v); }
  pc = 0x418f89; continue;
 }
 0x418ef4 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x418f45; continue; }
  pc = 0x418efa; continue;
 }
 0x418efa => {
  { cpu.sub32(cpu.esi, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x418f89; continue; }
  pc = 0x418f02; continue;
 }
 0x418f02 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x418f09); f_00441c70(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x418f45; continue; }
  pc = 0x418f11; continue;
 }
 0x418f11 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.esi, cpu.edx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x418f45; continue; }
  pc = 0x418f1a; continue;
 }
 0x418f1a => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x418f36; continue; }
  pc = 0x418f26; continue;
 }
 0x418f26 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x418f26; continue; }
  pc = 0x418f36; continue;
 }
 0x418f36 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { let v: u32 = cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebx)), cpu.edi); cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  pc = 0x418f89; continue;
 }
 0x418f45 => {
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
  cpu.push(0x418f5f); f_00441d00(cpu);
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
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  pc = 0x418f89; continue;
 }
 0x418f89 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x164u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x457a0000u32; cpu.w32(0x160u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x174u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x178u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x1u32; cpu.w32(0x170u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00418fd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x418fd0); }
 let mut pc: u32 = 0x418fd0;
 loop { match pc {
 0x418fd0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = 0x9b1f88u32; cpu.push(v); }
  { let v = 0x9b1f88u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x418fe3); f_0041af60(cpu);
  { let v = 0x9b1428u32; cpu.push(v); }
  { let v = 0x9b1428u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x418ff5); f_0041af60(cpu);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00419000(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x419000); }
 let mut pc: u32 = 0x419000;
 loop { match pc {
 0x419000 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x419008); f_0041da00(cpu);
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x419011); f_00419020(cpu);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00419020(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x419020); }
 let mut pc: u32 = 0x419020;
 loop { match pc {
 0x419020 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d1c28u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x14u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  cpu.push(0x419042); f_00408470(cpu);
  { let v: u32 = cpu.r32(0xb06164u32); cpu.ecx = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.ecx & 0xfffffffdu32; cpu.ecx = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xb06164u32, v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xd0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x41907a); f_0049e340(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x4190d1; continue; }
  pc = 0x419080; continue;
 }
 0x419080 => {
  { let v: u32 = cpu.r32(0x150u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.edx, 4u32); cpu.edx = v; }
  { cpu.and8((cpu.edx as u8), 0x1u8); }
  if cpu.zf { pc = 0x4190bf; continue; }
  pc = 0x41908e; continue;
 }
 0x41908e => {
  { cpu.sub32(cpu.esi, cpu.edi); }
  if cpu.zf { pc = 0x4190bf; continue; }
  pc = 0x419092; continue;
 }
 0x419092 => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x419099); f_004c2090(cpu);
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  pc = 0x4190bf; continue;
 }
 0x4190bf => {
  { let v: u32 = cpu.r32(0xd0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4190cb); f_0049e370(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if !cpu.zf { pc = 0x419080; continue; }
  pc = 0x4190d1; continue;
 }
 0x4190d1 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if !cpu.zf { pc = 0x4190e3; continue; }
  pc = 0x4190dd; continue;
 }
 0x4190dd => {
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  pc = 0x419113; continue;
 }
 0x4190e3 => {
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x419113; continue; }
  pc = 0x4190eb; continue;
 }
 0x4190eb => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  cpu.push(0x4190f2); f_004a0030(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x41910b; continue; }
  pc = 0x419105; continue;
 }
 0x419105 => {
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x41910f; continue; }
  pc = 0x419109; continue;
 }
 0x419109 => {
  pc = 0x4190eb; continue;
 }
 0x41910b => {
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  pc = 0x41910f; continue;
 }
 0x41910f => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  pc = 0x419113; continue;
 }
 0x419113 => {
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x419139; continue; }
  pc = 0x41911f; continue;
 }
 0x41911f => {
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if cpu.zf { pc = 0x419139; continue; }
  pc = 0x419127; continue;
 }
 0x419127 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x419130); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  if !cpu.zf { pc = 0x41911f; continue; }
  pc = 0x419139; continue;
 }
 0x419139 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00419150(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x419150); }
 let mut pc: u32 = 0x419150;
 loop { match pc {
 0x419150 => {
  { let v: u32 = cpu.r32(0xb06164u32); cpu.eax = v; }
  { let v: u8 = cpu.or8((cpu.eax as u8), 0x2u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax; cpu.w32(0xb06164u32, v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00419160(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x419160); }
 let mut pc: u32 = 0x419160;
 loop { match pc {
 0x419160 => {
  { let v = cpu.rf32(0xad6650u32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x88u32); cpu.esp = v; }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0x4e0cc0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x419184); f_004c20ee(cpu);
  { let v = cpu.rf32(0xad6650u32); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x4d5658u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x4191c1; continue; }
  pc = 0x41919a; continue;
 }
 0x41919a => {
  { let v: u32 = cpu.r32(0x9b2ad8u32); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x9b2adcu32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x9b2ae0u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x9b2ae4u32); cpu.edx = v; }
  pc = 0x419220; continue;
 }
 0x4191c1 => {
  { let v = cpu.rf32(0xad6650u32); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x4d5654u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x4191fb; continue; }
  pc = 0x4191d4; continue;
 }
 0x4191d4 => {
  { let v: u32 = cpu.r32(0x9b2a48u32); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x9b2a4cu32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x9b2a50u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x9b2a54u32); cpu.edx = v; }
  pc = 0x419220; continue;
 }
 0x4191fb => {
  { let v: u32 = cpu.r32(0x9b2a88u32); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x9b2a8cu32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x9b2a90u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x9b2a94u32); cpu.edx = v; }
  pc = 0x419220; continue;
 }
 0x419220 => {
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xccu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  cpu.push(0x41922e); f_004b0320(cpu);
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x18u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0xccu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x41924a); f_004b0690(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = (cpu.r32(0x14u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0xccu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.st(0) * cpu.rf32(0x4d55b0u32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)) - cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x41926b); f_004b0690(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = (cpu.r32(0x14u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0xccu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x419282); f_004b0360(cpu);
  { let v: u32 = cpu.r32(0x9b2ad8u32); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x9b2adcu32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x9b2ae0u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x9b2ae4u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xccu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  cpu.push(0x4192b5); f_004b0320(cpu);
  { let v: u32 = cpu.r32(0xb12898u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xb12894u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xb12890u32); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = 0x4e0cacu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4192d8); f_004c20ee(cpu);
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x18u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xccu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x4192f7); f_004b0690(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = (cpu.r32(0x10u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0xccu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.st(0) + cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)) - cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x419314); f_004b0690(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = (cpu.r32(0x14u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0xccu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x41932b); f_004b0360(cpu);
  { let v = (cpu.r32(0xb1288cu32) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0xb12888u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xb12884u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0) * cpu.rf32(0x4d5650u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4e0c98u32; cpu.push(v); }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x419359); f_004c20ee(cpu);
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x18u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0xccu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x419378); f_004b0690(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = (cpu.r32(0x10u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0xccu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)) - cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x419393); f_004b0690(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = (cpu.r32(0x14u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0xccu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x4193aa); f_004b0360(cpu);
  { let v: u32 = cpu.r32(0x9b2a98u32); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x9b2a9cu32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x9b2aa0u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x9b2aa4u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xccu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  cpu.push(0x4193dd); f_004b0320(cpu);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x88u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004193f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4193f0); }
 let mut pc: u32 = 0x4193f0;
 loop { match pc {
 0x4193f0 => {
  { let v: u32 = cpu.r32(0xb0616cu32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  if !cpu.zf { pc = 0x419401; continue; }
  pc = 0x4193fc; continue;
 }
 0x4193fc => {
  cpu.push(0x419401); f_00419b40(cpu);
  pc = 0x419401; continue;
 }
 0x419401 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x419408); f_00419a90(cpu);
  { let v: u32 = cpu.r32(0xad6630u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x419424; continue; }
  pc = 0x419414; continue;
 }
 0x419414 => {
  { let v: u32 = cpu.r32(0xb0616cu32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x419424; continue; }
  pc = 0x41941d; continue;
 }
 0x41941d => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x419424); f_00419160(cpu);
  pc = 0x419424; continue;
 }
 0x419424 => {
  { let v: u32 = cpu.r32(0xad9e38u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x41943e; continue; }
  pc = 0x419431; continue;
 }
 0x419431 => {
  { let v: u32 = cpu.r32(0xad9e3cu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x41944c; continue; }
  pc = 0x41943e; continue;
 }
 0x41943e => {
  { let v: u32 = cpu.r32(0xb0616cu32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x419479; continue; }
  pc = 0x419447; continue;
 }
 0x419447 => {
  cpu.push(0x41944c); f_00423ec0(cpu);
  pc = 0x41944c; continue;
 }
 0x41944c => {
  { let v: u32 = cpu.r32(0xb0616cu32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x419479; continue; }
  pc = 0x419455; continue;
 }
 0x419455 => {
  { let v: u32 = cpu.r32(0x502184u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x419461; continue; }
  pc = 0x41945e; continue;
 }
 0x41945e => {
  let t = cpu.r32(0x14u32.wrapping_add(cpu.eax)); cpu.push(0x419461); cpu.call(t);
  pc = 0x419461; continue;
 }
 0x419461 => {
  { let v: u32 = cpu.r32(0x170u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x419474; continue; }
  pc = 0x41946d; continue;
 }
 0x41946d => {
  cpu.push(0x419472); f_00419770(cpu);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x419474 => {
  cpu.push(0x419479); f_00419480(cpu);
  pc = 0x419479; continue;
 }
 0x419479 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00419480(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x419480); }
 let mut pc: u32 = 0x419480;
 loop { match pc {
 0x419480 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x38u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.rf32(0x160u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x4d5338u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if !cpu.zf { pc = 0x419762; continue; }
  pc = 0x41949f; continue;
 }
 0x41949f => {
  { let v = cpu.rf32(0x160u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x4d5660u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.rf32(0x160u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x4194d2; continue; }
  pc = 0x4194b8; continue;
 }
 0x4194b8 => {
  { let v = cpu.st(0) - cpu.rf32(0x4d5660u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x4d5608u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x164u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x4d53e8u32) - cpu.st(0); cpu.set_st(0, v); }
  pc = 0x4194f1; continue;
 }
 0x4194d2 => {
  { let a = cpu.st(0); let b = cpu.rf32(0x4d565cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x419506; continue; }
  pc = 0x4194df; continue;
 }
 0x4194df => {
  { let v = cpu.rf32(0x160u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4d5608u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x164u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  pc = 0x4194f1; continue;
 }
 0x4194f1 => {
  { let v = cpu.st(0); cpu.wf32(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x4d53e8u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x419510; continue; }
  pc = 0x419506; continue;
 }
 0x419506 => {
  { let v: u32 = 0x3f800000u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  pc = 0x419529; continue;
 }
 0x419510 => {
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x4d5338u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x419529; continue; }
  pc = 0x419521; continue;
 }
 0x419521 => {
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  pc = 0x419529; continue;
 }
 0x419529 => {
  { let v: u32 = cpu.r32(0x16cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4195f8; continue; }
  pc = 0x419537; continue;
 }
 0x419537 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x419739; continue; }
  pc = 0x419542; continue;
 }
 0x419542 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  let t = cpu.r32(0xc98788u32); cpu.push(0x419565); cpu.call(t);
  { let v: u32 = cpu.r32(0x16cu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0xc98800u32); cpu.push(0x419575); cpu.call(t);
  { let v: u32 = cpu.r32(0x16cu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x18u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x1cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  let t = cpu.r32(0xc98804u32); cpu.push(0x419591); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x16cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = (cpu.r32(0x18u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf32(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x18u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x3f800000u32; cpu.push(v); }
  { let v = 0x3f800000u32; cpu.push(v); }
  { let v = cpu.st(0) - cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4d53dcu32); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x14u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0) - cpu.rf32(0x34u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x4d53dcu32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  let t = cpu.r32(0xc98790u32); cpu.push(0x4195f0); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x24u32); cpu.esp = v; }
  pc = 0x419739; continue;
 }
 0x4195f8 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x41960c); f_0049f640(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0xccu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  cpu.push(0x419632); f_004b0320(cpu);
  { let v: u32 = cpu.r32(0x168u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x34u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ebx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x419646); f_004a01a0(cpu);
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x4d53e8u32); cpu.set_st(0, v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x4d53e8u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x24u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x28u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x30u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x2cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.eax; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xccu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x4196a2); f_004b03c0(cpu);
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x3f800000u32; cpu.push(v); }
  { let v = 0x3f800000u32; cpu.push(v); }
  { let v = 0x3f800000u32; cpu.push(v); }
  { let v: u32 = 0x44u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x4196bb); f_0049f640(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0xccu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  cpu.push(0x4196e1); f_004b0320(cpu);
  { let v: u32 = cpu.r32(0x168u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x34u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x4196fa); f_004a01a0(cpu);
  { let v: u32 = cpu.r32(0xccu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x419706); f_004b03c0(cpu);
  { let v: u32 = cpu.r32(0x9b2a98u32); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x9b2a9cu32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x9b2aa0u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x9b2aa4u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xccu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  cpu.push(0x419739); f_004b0320(cpu);
  pc = 0x419739; continue;
 }
 0x419739 => {
  { let v = (cpu.r32(0xb06204u32) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.rf32(0x160u32.wrapping_add(cpu.esi)) - cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x160u32.wrapping_add(cpu.esi), v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x4d5338u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x419762; continue; }
  pc = 0x419758; continue;
 }
 0x419758 => {
  { let v: u32 = 0x0u32; cpu.w32(0x160u32.wrapping_add(cpu.esi), v); }
  pc = 0x419762; continue;
 }
 0x419762 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x38u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00419770(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x419770); }
 let mut pc: u32 = 0x419770;
 loop { match pc {
 0x419770 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x48u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v = cpu.rf32(0x160u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x4d5338u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = 0x1u32; cpu.ebx = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if !cpu.zf { pc = 0x419a7b; continue; }
  pc = 0x419797; continue;
 }
 0x419797 => {
  { let v = cpu.rf32(0x160u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x4d5660u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.rf32(0x160u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x4197ca; continue; }
  pc = 0x4197b0; continue;
 }
 0x4197b0 => {
  { let v = cpu.st(0) - cpu.rf32(0x4d5660u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x4d5608u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x164u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x4d53e8u32) - cpu.st(0); cpu.set_st(0, v); }
  pc = 0x4197e9; continue;
 }
 0x4197ca => {
  { let a = cpu.st(0); let b = cpu.rf32(0x4d565cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x4197fe; continue; }
  pc = 0x4197d7; continue;
 }
 0x4197d7 => {
  { let v = cpu.rf32(0x160u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4d5608u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x164u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  pc = 0x4197e9; continue;
 }
 0x4197e9 => {
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x4d53e8u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x419808; continue; }
  pc = 0x4197fe; continue;
 }
 0x4197fe => {
  { let v: u32 = 0x3f800000u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x419821; continue;
 }
 0x419808 => {
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x4d5338u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x419821; continue; }
  pc = 0x419819; continue;
 }
 0x419819 => {
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x419821; continue;
 }
 0x419821 => {
  { let v = (cpu.r32(0x174u32.wrapping_add(cpu.esi)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4d5668u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x3cu32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  cpu.push(0x419835); f_004c22b8(cpu);
  { let v: u32 = cpu.r32(0xccu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x178u32.wrapping_add(cpu.esi)); cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x41984a); f_004b0690(cpu);
  { let v: u32 = 0x1e0u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x18u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4d5664u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x40u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  cpu.push(0x419869); f_004c22b8(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x174u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x41987e; continue; }
  pc = 0x419878; continue;
 }
 0x419878 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  pc = 0x41987e; continue;
 }
 0x41987e => {
  { cpu.sub32(cpu.ebp, 0xffffffffu32); }
  if !cpu.zf { pc = 0x419890; continue; }
  pc = 0x419883; continue;
 }
 0x419883 => {
  { let v: u32 = 0x1u32; cpu.edi = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  pc = 0x419890; continue;
 }
 0x419890 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = 0x38u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x4198a4); f_0049f640(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0xccu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  cpu.push(0x4198ca); f_004b0320(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x168u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = (cpu.r32(0x10u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x48u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = (cpu.r32(0x10u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x28u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x419904); f_004a01a0(cpu);
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x28u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x4u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x2cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x30u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x34u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.edx; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xccu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x40u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x54u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x41995e); f_004b03c0(cpu);
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0x3f800000u32; cpu.push(v); }
  { let v = 0x3f800000u32; cpu.push(v); }
  { let v = 0x3f800000u32; cpu.push(v); }
  { let v: u32 = 0x58u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x419977); f_0049f640(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0xccu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  cpu.push(0x41999d); f_004b0320(cpu);
  { let v = (cpu.r32(0x14u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x168u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x48u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x24u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = (cpu.r32(0x1cu32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ebp = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x28u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x4199c1); f_004a01a0(cpu);
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x34u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x30u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x4u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x38u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x3cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x44u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x40u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.eax; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xccu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x50u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x54u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x419a17); f_004b03c0(cpu);
  { let v: u32 = cpu.r32(0x9b2a98u32); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x9b2a9cu32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x9b2aa0u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x9b2aa4u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xccu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  cpu.push(0x419a4a); f_004b0320(cpu);
  { let v = (cpu.r32(0xb06204u32) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.rf32(0x160u32.wrapping_add(cpu.esi)) - cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x160u32.wrapping_add(cpu.esi), v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x4d5338u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x419a81; continue; }
  pc = 0x419a69; continue;
 }
 0x419a69 => {
  { let v: u32 = 0x0u32; cpu.w32(0x160u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x48u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x419a7b => {
  { let v: u32 = cpu.edi; cpu.w32(0x170u32.wrapping_add(cpu.esi), v); }
  pc = 0x419a81; continue;
 }
 0x419a81 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x48u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00419a90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x419a90); }
 let mut pc: u32 = 0x419a90;
 loop { match pc {
 0x419a90 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x14u32); cpu.esp = v; }
  { let v = (cpu.r32(0xb129f4u32) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) * cpu.rf32(0x4d566cu32); cpu.set_st(0, v); }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x3f800000u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.esp), v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x4d5338u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if cpu.zf { pc = 0x419ae2; continue; }
  pc = 0x419ad3; continue;
 }
 0x419ad3 => {
  { let v: u32 = 0x0u32; cpu.w32(0x17cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x419ae2 => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x17cu32.wrapping_add(cpu.esi), v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0xc98788u32); cpu.push(0x419af7); cpu.call(t);
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x40u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  let t = cpu.r32(0xc987a4u32); cpu.push(0x419b0f); cpu.call(t);
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x40u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = cpu.rf32(0x40u32.wrapping_add(cpu.esi)) - cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0x0u32; cpu.push(v); }
  let t = cpu.r32(0xc987a4u32); cpu.push(0x419b30); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00419b40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x419b40); }
 let mut pc: u32 = 0x419b40;
 loop { match pc {
 0x419b40 => {
  { let v = cpu.rf32(0xb12cd8u32); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x4d5338u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x419b99; continue; }
  pc = 0x419b56; continue;
 }
 0x419b56 => {
  { let v = 0xb12cccu32; cpu.push(v); }
  let t = cpu.r32(0xc98788u32); cpu.push(0x419b61); cpu.call(t);
  { let v: u32 = cpu.r32(0xb129f0u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x419b84; continue; }
  pc = 0x419b6d; continue;
 }
 0x419b6d => {
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  let t = cpu.r32(0xc987a8u32); cpu.push(0x419b7f); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x419b84 => {
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  let t = cpu.r32(0xc987a4u32); cpu.push(0x419b96); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  pc = 0x419b99; continue;
 }
 0x419b99 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00419ba0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x419ba0); }
 let mut pc: u32 = 0x419ba0;
 loop { match pc {
 0x419ba0 => {
  { let v: u32 = cpu.r32(0xb06160u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.sub32(cpu.eax, 0x1u32); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  if cpu.zf { pc = 0x419bb2; continue; }
  pc = 0x419bad; continue;
 }
 0x419bad => {
  cpu.push(0x419bb2); f_00424080(cpu);
  pc = 0x419bb2; continue;
 }
 0x419bb2 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x419bb9); f_0049ee80(cpu);
  let t = cpu.r32(0xc98784u32); cpu.push(0x419bbf); cpu.call(t);
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x419bc6); f_004193f0(cpu);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00419c10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x419c10); }
 let mut pc: u32 = 0x419c10;
 loop { match pc {
 0x419c10 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  pc = cpu.r32(0x40u32.wrapping_add(cpu.eax)); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00419c20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x419c20); }
 let mut pc: u32 = 0x419c20;
 loop { match pc {
 0x419c20 => {
  cpu.push(0x419c25); f_00419c30(cpu);
  pc = 0x419c60; continue;
 }
 0x419c60 => {
  { let v = 0x419c70u32; cpu.push(v); }
  cpu.push(0x419c6a); f_004c1bee(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00419c30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x419c30); }
 let mut pc: u32 = 0x419c30;
 loop { match pc {
 0x419c30 => {
  { let v = 0x128u32; cpu.push(v); }
  { let v = 0x419c90u32; cpu.push(v); }
  { let v = 0x502040u32; cpu.push(v); }
  { let v = 0x4e0cd4u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x4e0cccu32; cpu.push(v); }
  { let v: u32 = 0x502010u32; cpu.ecx = v; }
  cpu.push(0x419c55); f_004242c0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00419c70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x419c70); }
 let mut pc: u32 = 0x419c70;
 loop { match pc {
 0x419c70 => {
  { let v: u8 = cpu.r8(0x50203cu32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x419c8e; continue; }
  pc = 0x419c7c; continue;
 }
 0x419c7c => {
  { let v: u8 = (cpu.ecx as u8) | (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x50203cu32, v); }
  { let v: u32 = 0x502010u32; cpu.ecx = v; }
  pc = 0x4243d0; continue;
 }
 0x419c8e => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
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
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00419c90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x419c90); }
 let mut pc: u32 = 0x419c90;
 loop { match pc {
 0x419c90 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d1c4bu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x128u32; cpu.push(v); }
  cpu.push(0x419cb0); f_00424780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x419cd9; continue; }
  pc = 0x419cc3; continue;
 }
 0x419cc3 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x419cca); f_00419db0(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x419cd9 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00419cf0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x419cf0); }
 let mut pc: u32 = 0x419cf0;
 loop { match pc {
 0x419cf0 => {
  { let v: u32 = 0x502010u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00419d00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x419d00); }
 let mut pc: u32 = 0x419d00;
 loop { match pc {
 0x419d00 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d1c73u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x4d5670u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = 0x1u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x419d31); f_00419e30(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x419d69; continue; }
  pc = 0x419d3d; continue;
 }
 0x419d3d => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  if !cpu.sf { pc = 0x419d62; continue; }
  pc = 0x419d46; continue;
 }
 0x419d46 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x419d62; continue; }
  pc = 0x419d4a; continue;
 }
 0x419d4a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x419d59; continue; }
  pc = 0x419d50; continue;
 }
 0x419d50 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x419d56); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x419d59; continue;
 }
 0x419d59 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x419d5f); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x419d62; continue;
 }
 0x419d62 => {
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.edi), v); }
  pc = 0x419d69; continue;
 }
 0x419d69 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x419d78); f_00424820(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00419d90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x419d90); }
 let mut pc: u32 = 0x419d90;
 loop { match pc {
 0x419d90 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x419d98); f_00419d00(cpu);
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.esp)), 0x1u8); }
  if cpu.zf { pc = 0x419da8; continue; }
  pc = 0x419d9f; continue;
 }
 0x419d9f => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x419da5); f_004247c0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x419da8; continue;
 }
 0x419da8 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00419db0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x419db0); }
 let mut pc: u32 = 0x419db0;
 loop { match pc {
 0x419db0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d1c88u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x419dd4); f_004247f0(cpu);
  { let v: u32 = 0xcu32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x419dea); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x40u32; cpu.ecx = v; }
  { let v: u32 = 0x4d5670u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x120u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x11cu32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x8u32.wrapping_add(cpu.esi), v); }
  { cpu.stos(4, true); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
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
pub fn f_00419e30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x419e30); }
 let mut pc: u32 = 0x419e30;
 loop { match pc {
 0x419e30 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.sub8(cpu.r8(0x11cu32.wrapping_add(cpu.esi)), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x419e52; continue; }
  pc = 0x419e3f; continue;
 }
 0x419e3f => {
  { let v: u32 = cpu.r32(0x120u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x419e52; continue; }
  pc = 0x419e49; continue;
 }
 0x419e49 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x419e4f); f_00438de0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x419e52; continue;
 }
 0x419e52 => {
  { let v: u32 = 0x40u32; cpu.ecx = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x120u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x11cu32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x8u32.wrapping_add(cpu.esi), v); }
  { cpu.stos(4, true); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00419e80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x419e80); }
 let mut pc: u32 = 0x419e80;
 loop { match pc {
 0x419e80 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00419e90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x419e90); }
 let mut pc: u32 = 0x419e90;
 loop { match pc {
 0x419e90 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00419ea0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x419ea0); }
 let mut pc: u32 = 0x419ea0;
 loop { match pc {
 0x419ea0 => {
  { let v: u32 = cpu.r32(0x120u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x18u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = 0x0u8; cpu.w8(0x8u32.wrapping_add(cpu.ecx), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00419ec0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x419ec0); }
 let mut pc: u32 = 0x419ec0;
 loop { match pc {
 0x419ec0 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if cpu.cf { pc = 0x419ecd; continue; }
  pc = 0x419eca; continue;
 }
 0x419eca => {
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x419ecd => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0xau8); }
  if cpu.zf { pc = 0x419ee2; continue; }
  pc = 0x419ed2; continue;
 }
 0x419ed2 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if !cpu.cf { pc = 0x419eca; continue; }
  pc = 0x419ed9; continue;
 }
 0x419ed9 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.ecx), v); }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0xau8); }
  if !cpu.zf { pc = 0x419ed2; continue; }
  pc = 0x419ee2; continue;
 }
 0x419ee2 => {
  { let v: u8 = cpu.xor8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00419ef0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x419ef0); }
 let mut pc: u32 = 0x419ef0;
 loop { match pc {
 0x419ef0 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if cpu.cf { pc = 0x419f0f; continue; }
  pc = 0x419efa; continue;
 }
 0x419efa => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x4e0cdcu32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x419f0c); f_0042d340(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x419f0f; continue;
 }
 0x419f0f => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00419f10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x419f10); }
 let mut pc: u32 = 0x419f10;
 loop { match pc {
 0x419f10 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x419f19); f_00419ef0(cpu);
  { let v: u8 = cpu.r8(0xcu32.wrapping_add(cpu.esp)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  pc = 0x419f1d; continue;
 }
 0x419f1d => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0x20u8); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x419f2a; continue; }
  pc = 0x419f26; continue;
 }
 0x419f26 => {
  { cpu.sub8((cpu.eax as u8), 0x2cu8); }
  if !cpu.zf { pc = 0x419f5b; continue; }
  pc = 0x419f2a; continue;
 }
 0x419f2a => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub8((cpu.eax as u8), 0xau8); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  if !cpu.zf { pc = 0x419f52; continue; }
  pc = 0x419f32; continue;
 }
 0x419f32 => {
  { cpu.and8((cpu.ebx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x419f4f; continue; }
  pc = 0x419f36; continue;
 }
 0x419f36 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x4e0d10u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x419f4c); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x419f4f; continue;
 }
 0x419f4f => {
  { let v: u32 = cpu.inc32(cpu.r32(0x18u32.wrapping_add(cpu.esi))); cpu.w32(0x18u32.wrapping_add(cpu.esi), v); }
  pc = 0x419f52; continue;
 }
 0x419f52 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x419f59); f_00419ef0(cpu);
  pc = 0x419f1d; continue;
 }
 0x419f5b => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00419f60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x419f60); }
 let mut pc: u32 = 0x419f60;
 loop { match pc {
 0x419f60 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.cf { pc = 0x419f85; continue; }
  pc = 0x419f6a; continue;
 }
 0x419f6a => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), 0x3bu8); }
  if !cpu.zf { pc = 0x419f74; continue; }
  pc = 0x419f71; continue;
 }
 0x419f71 => {
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x419f74 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.cf { pc = 0x419f85; continue; }
  pc = 0x419f79; continue;
 }
 0x419f79 => {
  { cpu.sub8((cpu.edx as u8), 0x2fu8); }
  if !cpu.zf { pc = 0x419f85; continue; }
  pc = 0x419f7e; continue;
 }
 0x419f7e => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.edx as u8)); }
  if !cpu.zf { pc = 0x419f85; continue; }
  pc = 0x419f82; continue;
 }
 0x419f82 => {
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x419f85 => {
  { let v: u8 = cpu.xor8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00419f90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x419f90); }
 let mut pc: u32 = 0x419f90;
 loop { match pc {
 0x419f90 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x419f9e); f_00419f10(cpu);
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x419fa5); f_00419f60(cpu);
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x419fc3; continue; }
  pc = 0x419fa9; continue;
 }
 0x419fa9 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x419fb0); f_00419ec0(cpu);
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x419fb8); f_00419f10(cpu);
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x419fbf); f_00419f60(cpu);
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if !cpu.zf { pc = 0x419fa9; continue; }
  pc = 0x419fc3; continue;
 }
 0x419fc3 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00419fd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x419fd0); }
 let mut pc: u32 = 0x419fd0;
 loop { match pc {
 0x419fd0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.cf { pc = 0x419fe5; continue; }
  pc = 0x419fde; continue;
 }
 0x419fde => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u8 = cpu.xor8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x419fe5 => {
  { let v: u8 = cpu.r8(0xcu32.wrapping_add(cpu.esp)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  pc = 0x419fe9; continue;
 }
 0x419fe9 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), 0x20u8); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x41a010; continue; }
  pc = 0x419ff1; continue;
 }
 0x419ff1 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0xau8); }
  if !cpu.zf { pc = 0x41a000; continue; }
  pc = 0x419ff9; continue;
 }
 0x419ff9 => {
  { cpu.and8((cpu.ebx as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x419fde; continue; }
  pc = 0x419ffd; continue;
 }
 0x419ffd => {
  { let v: u32 = cpu.inc32(cpu.r32(0x18u32.wrapping_add(cpu.esi))); cpu.w32(0x18u32.wrapping_add(cpu.esi), v); }
  pc = 0x41a000; continue;
 }
 0x41a000 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  if !cpu.cf { pc = 0x419fde; continue; }
  pc = 0x41a00b; continue;
 }
 0x41a00b => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x20u8); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x419ff1; continue; }
  pc = 0x41a010; continue;
 }
 0x41a010 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x41a017); f_00419f60(cpu);
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x41a028; continue; }
  pc = 0x41a01b; continue;
 }
 0x41a01b => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x41a022); f_00419ec0(cpu);
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if !cpu.zf { pc = 0x419fde; continue; }
  pc = 0x41a026; continue;
 }
 0x41a026 => {
  pc = 0x419fe9; continue;
 }
 0x41a028 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041a030(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41a030); }
 let mut pc: u32 = 0x41a030;
 loop { match pc {
 0x41a030 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x41a047; continue; }
  pc = 0x41a03b; continue;
 }
 0x41a03b => {
  { let v: u8 = 0x0u8; cpu.w8(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x41a047 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x41a053); f_00419f90(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0x22u8); }
  if !cpu.zf { pc = 0x41a069; continue; }
  pc = 0x41a05c; continue;
 }
 0x41a05c => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x41a064); f_0041a190(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x41a069 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esi); cpu.ebp = v; }
  { cpu.sub8((cpu.eax as u8), 0x20u8); }
  { let v: u32 = cpu.ebp; cpu.edi = v; }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41a119; continue; }
  pc = 0x41a077; continue;
 }
 0x41a077 => {
  { cpu.sub8((cpu.eax as u8), 0x2cu8); }
  if cpu.zf { pc = 0x41a119; continue; }
  pc = 0x41a07f; continue;
 }
 0x41a07f => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x41a086); f_00419f60(cpu);
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if !cpu.zf { pc = 0x41a119; continue; }
  pc = 0x41a08e; continue;
 }
 0x41a08e => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), 0x5cu8); }
  if !cpu.zf { pc = 0x41a0d8; continue; }
  pc = 0x41a098; continue;
 }
 0x41a098 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if !cpu.cf { pc = 0x41a0d8; continue; }
  pc = 0x41a0a0; continue;
 }
 0x41a0a0 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = (cpu.eax as u8) as i8 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0xffffffdeu32); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x50u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x41a0d4; continue; }
  pc = 0x41a0b1; continue;
 }
 0x41a0b1 => {
  { let v: u32 = cpu.xor32(cpu.edx, cpu.edx); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x41a138u32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  pc = cpu.r32(0x41a124u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x41a0c0 => {
  { let v: u8 = 0xau8; cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x41a0da; continue;
 }
 0x41a0c5 => {
  { let v: u8 = 0x27u8; cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x41a0da; continue;
 }
 0x41a0ca => {
  { let v: u8 = 0x22u8; cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x41a0da; continue;
 }
 0x41a0cf => {
  { let v: u8 = 0x5cu8; cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x41a0da; continue;
 }
 0x41a0d4 => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x41a0da; continue;
 }
 0x41a0d8 => {
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x41a0da; continue;
 }
 0x41a0da => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x11cu32.wrapping_add(cpu.esi); cpu.eax = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if !cpu.zf { pc = 0x41a105; continue; }
  pc = 0x41a0ec; continue;
 }
 0x41a0ec => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4e0d34u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x41a102); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x41a105; continue;
 }
 0x41a105 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.zf { pc = 0x41a119; continue; }
  pc = 0x41a10f; continue;
 }
 0x41a10f => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0x20u8); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x41a077; continue; }
  pc = 0x41a119; continue;
 }
 0x41a119 => {
  { let v: u32 = cpu.ebp; cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041a190(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41a190); }
 let mut pc: u32 = 0x41a190;
 loop { match pc {
 0x41a190 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x41a1a5; continue; }
  pc = 0x41a19a; continue;
 }
 0x41a19a => {
  { let v: u8 = 0x0u8; cpu.w8(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x41a1a5 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41a1b1); f_00419f90(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), 0x22u8); }
  if cpu.zf { pc = 0x41a1d2; continue; }
  pc = 0x41a1b9; continue;
 }
 0x41a1b9 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x4e0e10u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x41a1cf); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x41a1d2; continue;
 }
 0x41a1d2 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.ebp = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esi); cpu.ebx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.sub8((cpu.ecx as u8), 0x22u8); }
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  if cpu.zf { pc = 0x41a2b2; continue; }
  pc = 0x41a1f1; continue;
 }
 0x41a1f1 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edx)), 0xau8); }
  if !cpu.zf { pc = 0x41a212; continue; }
  pc = 0x41a1f9; continue;
 }
 0x41a1f9 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x4e0dd8u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x41a20f); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x41a212; continue;
 }
 0x41a212 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), 0x5cu8); }
  if !cpu.zf { pc = 0x41a25c; continue; }
  pc = 0x41a21c; continue;
 }
 0x41a21c => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if !cpu.cf { pc = 0x41a25c; continue; }
  pc = 0x41a224; continue;
 }
 0x41a224 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = (cpu.eax as u8) as i8 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0xffffffdeu32); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x50u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x41a258; continue; }
  pc = 0x41a235; continue;
 }
 0x41a235 => {
  { let v: u32 = cpu.xor32(cpu.edx, cpu.edx); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x41a2dcu32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  pc = cpu.r32(0x41a2c8u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x41a244 => {
  { let v: u8 = 0xau8; cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x41a25e; continue;
 }
 0x41a249 => {
  { let v: u8 = 0x27u8; cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x41a25e; continue;
 }
 0x41a24e => {
  { let v: u8 = 0x22u8; cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x41a25e; continue;
 }
 0x41a253 => {
  { let v: u8 = 0x5cu8; cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x41a25e; continue;
 }
 0x41a258 => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x41a25e; continue;
 }
 0x41a25c => {
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x41a25e; continue;
 }
 0x41a25e => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  if cpu.cf { pc = 0x41a283; continue; }
  pc = 0x41a26d; continue;
 }
 0x41a26d => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0x4e0d84u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x41a280); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x41a283; continue;
 }
 0x41a283 => {
  { let v: u32 = 0x11cu32.wrapping_add(cpu.esi); cpu.eax = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if !cpu.zf { pc = 0x41a2a6; continue; }
  pc = 0x41a28d; continue;
 }
 0x41a28d => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x4e0d5cu32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x41a2a3); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x41a2a6; continue;
 }
 0x41a2a6 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edx)), 0x22u8); }
  if !cpu.zf { pc = 0x41a1f1; continue; }
  pc = 0x41a2b2; continue;
 }
 0x41a2b2 => {
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041a330(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41a330); }
 let mut pc: u32 = 0x41a330;
 loop { match pc {
 0x41a330 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  cpu.push(0x41a33b); f_00419e30(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x120u32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x41a34c); f_00419ea0(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x124u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ebx.wrapping_add(0xcu32); cpu.ebx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x41a386; continue; }
  pc = 0x41a369; continue;
 }
 0x41a369 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x41a373); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 0x41a386 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x41a39f; continue; }
  pc = 0x41a38c; continue;
 }
 0x41a38c => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  pc = 0x41a407; continue;
 }
 0x41a39f => {
  { cpu.sub32(cpu.esi, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x41a434; continue; }
  pc = 0x41a3a7; continue;
 }
 0x41a3a7 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x41a3ae); f_00441c70(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x41a3f4; continue; }
  pc = 0x41a3b6; continue;
 }
 0x41a3b6 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.esi, cpu.edx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x41a3f4; continue; }
  pc = 0x41a3bf; continue;
 }
 0x41a3bf => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x41a3db; continue; }
  pc = 0x41a3cb; continue;
 }
 0x41a3cb => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x41a3cb; continue; }
  pc = 0x41a3db; continue;
 }
 0x41a3db => {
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
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 0x41a3f4 => {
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
  pc = 0x41a407; continue;
 }
 0x41a407 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x41a40e); f_00441d00(cpu);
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
  pc = 0x41a434; continue;
 }
 0x41a434 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041a440(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41a440); }
 let mut pc: u32 = 0x41a440;
 loop { match pc {
 0x41a440 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  cpu.push(0x41a44c); f_00419e30(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x41a45b); f_00431060(cpu);
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.ebp, 0xffffffffu32); }
  if !cpu.zf { pc = 0x41a479; continue; }
  pc = 0x41a465; continue;
 }
 0x41a465 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x4e0e44u32; cpu.push(v); }
  { let v = 0x4e0e38u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x41a476); f_00424900(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x41a479; continue;
 }
 0x41a479 => {
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x41a47f); f_004392e0(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x120u32.wrapping_add(cpu.ebx), v); }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41a4a5); f_00431090(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x120u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x41a4bc); f_0041a330(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x11cu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041a4d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41a4d0); }
 let mut pc: u32 = 0x41a4d0;
 loop { match pc {
 0x41a4d0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d1cbbu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x41a513; continue; }
  pc = 0x41a4fc; continue;
 }
 0x41a4fc => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u8 = (cpu.eax as u8) ^ (cpu.eax as u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 0x41a513 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x4d5678u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x41a535); f_0040a530(cpu);
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.esi.wrapping_add(0xa0u32); cpu.esi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub32(cpu.edx, cpu.ebx); }
  { let v: u32 = 0x1u32; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41a568; continue; }
  pc = 0x41a553; continue;
 }
 0x41a553 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0xcu32); cpu.ecx = v; }
  pc = 0x41a558; continue;
 }
 0x41a558 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.ebp); }
  if cpu.zf { pc = 0x41a5eb; continue; }
  pc = 0x41a560; continue;
 }
 0x41a560 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x10u32); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if (cpu.sf != cpu.of) { pc = 0x41a558; continue; }
  pc = 0x41a568; continue;
 }
 0x41a568 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), cpu.ebx); }
  if !cpu.zf { pc = 0x41a579; continue; }
  pc = 0x41a56c; continue;
 }
 0x41a56c => {
  { let v = 0xau32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x41a575); f_0041b180(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  pc = 0x41a579; continue;
 }
 0x41a579 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if !cpu.zf { pc = 0x41a591; continue; }
  pc = 0x41a583; continue;
 }
 0x41a583 => {
  { let v: u32 = cpu.eax.wrapping_add(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41a58d); f_0041b180(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  pc = 0x41a591; continue;
 }
 0x41a591 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edi, 4u32); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.edx); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if cpu.zf { pc = 0x41a5bd; continue; }
  pc = 0x41a5a2; continue;
 }
 0x41a5a2 => {
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x41a5ae; continue; }
  pc = 0x41a5a6; continue;
 }
 0x41a5a6 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x41a5ae); f_0040a570(cpu);
  pc = 0x41a5ae; continue;
 }
 0x41a5ae => {
  { cpu.sub32(cpu.ebp, cpu.ebx); }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.edi), v); }
  if cpu.zf { pc = 0x41a5bd; continue; }
  pc = 0x41a5b5; continue;
 }
 0x41a5b5 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x41a5bd); f_0040a530(cpu);
  pc = 0x41a5bd; continue;
 }
 0x41a5bd => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v = 0x50u32; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x41a5cb); f_004341e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u8 = 0x2u8; cpu.w8(0x2cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x41a629; continue; }
  pc = 0x41a5db; continue;
 }
 0x41a5db => {
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x41a5e7); f_00435a20(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x41a62b; continue;
 }
 0x41a5eb => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x41a568; continue; }
  pc = 0x41a5f4; continue;
 }
 0x41a5f4 => {
  { cpu.sub32(cpu.ebp, cpu.ebx); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x4d5344u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x41a612; continue; }
  pc = 0x41a608; continue;
 }
 0x41a608 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x41a612); f_0040a570(cpu);
  pc = 0x41a612; continue;
 }
 0x41a612 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u8 = (cpu.eax as u8) ^ (cpu.eax as u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 0x41a629 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x41a62b; continue;
 }
 0x41a62b => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xacu32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = 0xacu32.wrapping_add(cpu.edx); cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if !cpu.zf { pc = 0x41a64d; continue; }
  pc = 0x41a644; continue;
 }
 0x41a644 => {
  { let v = 0xau32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x41a64d); f_004bee60(cpu);
  pc = 0x41a64d; continue;
 }
 0x41a64d => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if !cpu.zf { pc = 0x41a661; continue; }
  pc = 0x41a657; continue;
 }
 0x41a657 => {
  { let v: u32 = cpu.eax.wrapping_add(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41a661); f_004bee60(cpu);
  pc = 0x41a661; continue;
 }
 0x41a661 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x4d5344u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x41a6d0; continue; }
  pc = 0x41a680; continue;
 }
 0x41a680 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { cpu.sub32(cpu.ecx, cpu.edx); }
  if !cpu.zf { pc = 0x41a6ba; continue; }
  pc = 0x41a68b; continue;
 }
 0x41a68b => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.esi = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { cpu.sub32(cpu.esi, cpu.edx); }
  if !cpu.zf { pc = 0x41a69b; continue; }
  pc = 0x41a696; continue;
 }
 0x41a696 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x41a6d0; continue;
 }
 0x41a69b => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x41a6d0; continue;
 }
 0x41a6ba => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  pc = 0x41a6d0; continue;
 }
 0x41a6d0 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041a6f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41a6f0); }
 let mut pc: u32 = 0x41a6f0;
 loop { match pc {
 0x41a6f0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d1ce0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  if !cpu.zf { pc = 0x41a71f; continue; }
  pc = 0x41a718; continue;
 }
 0x41a718 => {
  { let v: u8 = (cpu.eax as u8) ^ (cpu.eax as u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x41a90d; continue;
 }
 0x41a71f => {
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x4d5678u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x41a741); f_0040a610(cpu);
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.sub32(cpu.edx, cpu.ebx); }
  { let v: u32 = 0x1u32; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41a777; continue; }
  pc = 0x41a755; continue;
 }
 0x41a755 => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0xcu32); cpu.eax = v; }
  pc = 0x41a75e; continue;
 }
 0x41a75e => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ebp = v; }
  { cpu.sub32(cpu.ebp, cpu.edi); }
  if cpu.zf { pc = 0x41a772; continue; }
  pc = 0x41a768; continue;
 }
 0x41a768 => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x10u32); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.edx); }
  if (cpu.sf != cpu.of) { pc = 0x41a75e; continue; }
  pc = 0x41a770; continue;
 }
 0x41a770 => {
  pc = 0x41a777; continue;
 }
 0x41a772 => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if !cpu.zf { pc = 0x41a7a0; continue; }
  pc = 0x41a777; continue;
 }
 0x41a777 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = 0x4d5344u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x41a799; continue; }
  pc = 0x41a78f; continue;
 }
 0x41a78f => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x41a799); f_0040a570(cpu);
  pc = 0x41a799; continue;
 }
 0x41a799 => {
  { let v: u8 = (cpu.eax as u8) ^ (cpu.eax as u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x41a90d; continue;
 }
 0x41a7a0 => {
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.sub32(cpu.edx, cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41a7c1; continue; }
  pc = 0x41a7ac; continue;
 }
 0x41a7ac => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0xcu32); cpu.eax = v; }
  pc = 0x41a7b5; continue;
 }
 0x41a7b5 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), cpu.edi); }
  if cpu.zf { pc = 0x41a80a; continue; }
  pc = 0x41a7b9; continue;
 }
 0x41a7b9 => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x10u32); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.edx); }
  if (cpu.sf != cpu.of) { pc = 0x41a7b5; continue; }
  pc = 0x41a7c1; continue;
 }
 0x41a7c1 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x41a7c3; continue;
 }
 0x41a7c3 => {
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41a7cf; continue; }
  pc = 0x41a7c7; continue;
 }
 0x41a7c7 => {
  { cpu.sub32(cpu.edi, cpu.r32(0xb0u32.wrapping_add(cpu.esi))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41a7de; continue; }
  pc = 0x41a7cf; continue;
 }
 0x41a7cf => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x41a7db); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x41a7de; continue;
 }
 0x41a7de => {
  { let v: u32 = cpu.r32(0xacu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax).wrapping_add(cpu.edi.wrapping_mul(4))); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x41a7f3; continue; }
  pc = 0x41a7ec; continue;
 }
 0x41a7ec => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x41a7f3); cpu.call(t);
  pc = 0x41a7f3; continue;
 }
 0x41a7f3 => {
  { cpu.sub32(cpu.r32(0xacu32.wrapping_add(cpu.esi)), cpu.ebx); }
  if !cpu.zf { pc = 0x41a80f; continue; }
  pc = 0x41a7fb; continue;
 }
 0x41a7fb => {
  { let v = 0x4df3b8u32; cpu.push(v); }
  cpu.push(0x41a805); f_0042d2a0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x41a856; continue;
 }
 0x41a80a => {
  { let v: u32 = 0x1u32.wrapping_add(cpu.ecx); cpu.edi = v; }
  pc = 0x41a7c3; continue;
 }
 0x41a80f => {
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41a847; continue; }
  pc = 0x41a813; continue;
 }
 0x41a813 => {
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x41a847; continue; }
  pc = 0x41a81d; continue;
 }
 0x41a81d => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.edi); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  { let v: u32 = cpu.ecx; cpu.w32(0xb0u32.wrapping_add(cpu.esi), v); }
  if (cpu.sf == cpu.of) { pc = 0x41a856; continue; }
  pc = 0x41a82d; continue;
 }
 0x41a82d => {
  { let v: u32 = cpu.r32(0xacu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x41a82d; continue; }
  pc = 0x41a845; continue;
 }
 0x41a845 => {
  pc = 0x41a856; continue;
 }
 0x41a847 => {
  { let v = 0x4df388u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x41a853); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x41a856; continue;
 }
 0x41a856 => {
  { cpu.sub32(cpu.r32(0xa0u32.wrapping_add(cpu.esi)), cpu.ebx); }
  if !cpu.zf { pc = 0x41a86d; continue; }
  pc = 0x41a85e; continue;
 }
 0x41a85e => {
  { let v = 0x4df3b8u32; cpu.push(v); }
  cpu.push(0x41a868); f_0042d2a0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x41a8e9; continue;
 }
 0x41a86d => {
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41a8da; continue; }
  pc = 0x41a871; continue;
 }
 0x41a871 => {
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x41a8da; continue; }
  pc = 0x41a87b; continue;
 }
 0x41a87b => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0xa4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf == cpu.of) { pc = 0x41a8e9; continue; }
  pc = 0x41a88b; continue;
 }
 0x41a88b => {
  { let v: u32 = cpu.edi; cpu.ebp = v; }
  { let v: u32 = cpu.shl32(cpu.ebp, 4u32); cpu.ebp = v; }
  pc = 0x41a890; continue;
 }
 0x41a890 => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.eax).wrapping_add(cpu.ebp.wrapping_mul(1))); cpu.ebx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebp.wrapping_mul(1)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax).wrapping_add(cpu.ebp.wrapping_mul(1))); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x41a8c0; continue; }
  pc = 0x41a8a5; continue;
 }
 0x41a8a5 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x41a8b1; continue; }
  pc = 0x41a8a9; continue;
 }
 0x41a8a9 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x41a8b1); f_0040a570(cpu);
  pc = 0x41a8b1; continue;
 }
 0x41a8b1 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.edi), v); }
  if cpu.zf { pc = 0x41a8c0; continue; }
  pc = 0x41a8b8; continue;
 }
 0x41a8b8 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x41a8c0); f_0040a530(cpu);
  pc = 0x41a8c0; continue;
 }
 0x41a8c0 => {
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.ebp.wrapping_add(0x10u32); cpu.ebp = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  { let v: u32 = cpu.eax; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { pc = 0x41a890; continue; }
  pc = 0x41a8d6; continue;
 }
 0x41a8d6 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x41a8e9; continue;
 }
 0x41a8da => {
  { let v = 0x4df388u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x41a8e6); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x41a8e9; continue;
 }
 0x41a8e9 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = 0x4d5344u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x41a90b; continue; }
  pc = 0x41a901; continue;
 }
 0x41a901 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x41a90b); f_0040a570(cpu);
  pc = 0x41a90b; continue;
 }
 0x41a90b => {
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x41a90d; continue;
 }
 0x41a90d => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x1cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041a930(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41a930); }
 let mut pc: u32 = 0x41a930;
 loop { match pc {
 0x41a930 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d1d0eu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x44u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x5cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u8 = (cpu.edx as u8) ^ (cpu.edx as u8); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.sub32(cpu.ecx, cpu.edi); }
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0xfu32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x41a970; continue; }
  pc = 0x41a96a; continue;
 }
 0x41a96a => {
  { let v: u32 = cpu.edi; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  pc = 0x41a977; continue;
 }
 0x41a970 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  pc = 0x41a977; continue;
 }
 0x41a977 => {
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.ebp; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41acc8; continue; }
  pc = 0x41a985; continue;
 }
 0x41a985 => {
  { let v: u32 = cpu.shl32(cpu.eax, 4u32); cpu.eax = v; }
  { cpu.sub32(cpu.ebp, cpu.edi); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41a999; continue; }
  pc = 0x41a991; continue;
 }
 0x41a991 => {
  { cpu.sub32(cpu.ebp, cpu.r32(0xa4u32.wrapping_add(cpu.ebx))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41a9a8; continue; }
  pc = 0x41a999; continue;
 }
 0x41a999 => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x41a9a5); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x41a9a8; continue;
 }
 0x41a9a8 => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x41aafa; continue; }
  pc = 0x41a9c2; continue;
 }
 0x41a9c2 => {
  { cpu.sub32(cpu.ebp, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41a9ce; continue; }
  pc = 0x41a9c6; continue;
 }
 0x41a9c6 => {
  { cpu.sub32(cpu.ebp, cpu.r32(0xb0u32.wrapping_add(cpu.ebx))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41a9dd; continue; }
  pc = 0x41a9ce; continue;
 }
 0x41a9ce => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x41a9da); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x41a9dd; continue;
 }
 0x41a9dd => {
  { let v: u32 = cpu.r32(0xacu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.ebp.wrapping_mul(4))); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.edi); }
  if cpu.zf { pc = 0x41a9f2; continue; }
  pc = 0x41a9eb; continue;
 }
 0x41a9eb => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x41a9f2); cpu.call(t);
  pc = 0x41a9f2; continue;
 }
 0x41a9f2 => {
  { cpu.sub32(cpu.r32(0xa0u32.wrapping_add(cpu.ebx)), cpu.edi); }
  if !cpu.zf { pc = 0x41aa09; continue; }
  pc = 0x41a9fa; continue;
 }
 0x41a9fa => {
  { let v = 0x4df3b8u32; cpu.push(v); }
  cpu.push(0x41aa04); f_0042d2a0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x41aa7a; continue;
 }
 0x41aa09 => {
  { cpu.sub32(cpu.ebp, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41aa96; continue; }
  pc = 0x41aa11; continue;
 }
 0x41aa11 => {
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.sub32(cpu.ebp, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x41aa96; continue; }
  pc = 0x41aa1b; continue;
 }
 0x41aa1b => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { cpu.sub32(cpu.ebp, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0xa4u32.wrapping_add(cpu.ebx), v); }
  if (cpu.sf == cpu.of) { pc = 0x41aa72; continue; }
  pc = 0x41aa27; continue;
 }
 0x41aa27 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.eax); cpu.ebx = v; }
  pc = 0x41aa2e; continue;
 }
 0x41aa2e => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(1))); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(1))); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(1)); cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x41aa62; continue; }
  pc = 0x41aa47; continue;
 }
 0x41aa47 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x41aa53; continue; }
  pc = 0x41aa4b; continue;
 }
 0x41aa4b => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x41aa53); f_0040a570(cpu);
  pc = 0x41aa53; continue;
 }
 0x41aa53 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  if cpu.zf { pc = 0x41aa62; continue; }
  pc = 0x41aa5a; continue;
 }
 0x41aa5a => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x41aa62); f_0040a530(cpu);
  pc = 0x41aa62; continue;
 }
 0x41aa62 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x10u32); cpu.ebx = v; }
  { cpu.sub32(cpu.ebp, cpu.r32(0xa4u32.wrapping_add(cpu.eax))); }
  if (cpu.sf != cpu.of) { pc = 0x41aa2e; continue; }
  pc = 0x41aa72; continue;
 }
 0x41aa72 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  pc = 0x41aa7a; continue;
 }
 0x41aa7a => {
  { let v: u32 = cpu.r32(0xacu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x41aaa7; continue; }
  pc = 0x41aa84; continue;
 }
 0x41aa84 => {
  { let v = 0x4df3b8u32; cpu.push(v); }
  cpu.push(0x41aa8e); f_0042d2a0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x41ac95; continue;
 }
 0x41aa96 => {
  { let v = 0x4df388u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x41aaa2); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x41aa7a; continue;
 }
 0x41aaa7 => {
  { cpu.and32(cpu.ebp, cpu.ebp); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41aae6; continue; }
  pc = 0x41aaab; continue;
 }
 0x41aaab => {
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.sub32(cpu.ebp, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x41aae6; continue; }
  pc = 0x41aab5; continue;
 }
 0x41aab5 => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  { let v: u32 = cpu.ecx; cpu.w32(0xb0u32.wrapping_add(cpu.ebx), v); }
  if (cpu.sf == cpu.of) { pc = 0x41ac95; continue; }
  pc = 0x41aac9; continue;
 }
 0x41aac9 => {
  { let v: u32 = cpu.r32(0xacu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x41aac9; continue; }
  pc = 0x41aae1; continue;
 }
 0x41aae1 => {
  pc = 0x41ac95; continue;
 }
 0x41aae6 => {
  { let v = 0x4df388u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x41aaf2); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x41ac95; continue;
 }
 0x41aafa => {
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x41ab01); f_004341e0(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.esi, cpu.edi); }
  { let v: u32 = cpu.edi; cpu.w32(0x5cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x41ab45; continue; }
  pc = 0x41ab12; continue;
 }
 0x41ab12 => {
  { cpu.sub32(cpu.ebp, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41ab1e; continue; }
  pc = 0x41ab16; continue;
 }
 0x41ab16 => {
  { cpu.sub32(cpu.ebp, cpu.r32(0xb0u32.wrapping_add(cpu.ebx))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41ab2d; continue; }
  pc = 0x41ab1e; continue;
 }
 0x41ab1e => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x41ab2a); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x41ab2d; continue;
 }
 0x41ab2d => {
  { let v: u32 = cpu.r32(0xacu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax).wrapping_add(cpu.ebp.wrapping_mul(4))); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x41ab3f); f_00435d60(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  pc = 0x41ab49; continue;
 }
 0x41ab45 => {
  { let v: u32 = cpu.edi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  pc = 0x41ab49; continue;
 }
 0x41ab49 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x5cu32.wrapping_add(cpu.esp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41ac55; continue; }
  pc = 0x41ab62; continue;
 }
 0x41ab62 => {
  { let v: u32 = 0x24u32; cpu.ebx = v; }
  pc = 0x41ab67; continue;
 }
 0x41ab67 => {
  { let v: u32 = cpu.r32(0x68u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x41aba5; continue; }
  pc = 0x41ab72; continue;
 }
 0x41ab72 => {
  { cpu.sub32(cpu.ebx, 0x24u32); }
  if (cpu.sf != cpu.of) { pc = 0x41aba5; continue; }
  pc = 0x41ab77; continue;
 }
 0x41ab77 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if (cpu.sf != cpu.of) { pc = 0x41aba5; continue; }
  pc = 0x41ab7e; continue;
 }
 0x41ab7e => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41ab86; continue; }
  pc = 0x41ab82; continue;
 }
 0x41ab82 => {
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41ab95; continue; }
  pc = 0x41ab86; continue;
 }
 0x41ab86 => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x41ab92); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x41ab95; continue;
 }
 0x41ab95 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0xffffffdcu32.wrapping_add(cpu.edx).wrapping_add(cpu.ebx.wrapping_mul(1)); cpu.ecx = v; }
  cpu.push(0x41aba1); f_004334b0(cpu);
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  pc = 0x41abb9; continue;
 }
 0x41aba5 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x41abb1); f_00436fd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x500a98u32; cpu.ebp = v; }
  pc = 0x41abb9; continue;
 }
 0x41abb9 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x41ac09; continue; }
  pc = 0x41abc4; continue;
 }
 0x41abc4 => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x41abcb); f_004c2090(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0x1u32; cpu.w32(0x5cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x41abf1; continue; }
  pc = 0x41abe0; continue;
 }
 0x41abe0 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x41abed); f_00407a80(cpu);
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  pc = 0x41abf3; continue;
 }
 0x41abf1 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x41abf3; continue;
 }
 0x41abf3 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x60u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.edx), v); }
  cpu.push(0x41ac09); f_00407450(cpu);
  pc = 0x41ac09; continue;
 }
 0x41ac09 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0x34u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x41ac13); f_004332a0(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x30u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x2u32; cpu.w32(0x60u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  cpu.push(0x41ac2c); f_004077c0(cpu);
  { let v: u32 = 0x30u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x5cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x41ac3d); f_00407ab0(cpu);
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x24u32); cpu.ebx = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x41ab67; continue; }
  pc = 0x41ac4d; continue;
 }
 0x41ac4d => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  pc = 0x41ac55; continue;
 }
 0x41ac55 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = 0x30u32.wrapping_add(cpu.edx); cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x41ac82; continue; }
  pc = 0x41ac67; continue;
 }
 0x41ac67 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x41ac73; continue; }
  pc = 0x41ac6b; continue;
 }
 0x41ac6b => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x41ac73); f_0040a570(cpu);
  pc = 0x41ac73; continue;
 }
 0x41ac73 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  if cpu.zf { pc = 0x41ac82; continue; }
  pc = 0x41ac7a; continue;
 }
 0x41ac7a => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x41ac82); f_0040a530(cpu);
  pc = 0x41ac82; continue;
 }
 0x41ac82 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41ac90); f_00437460(cpu);
  { let v: u8 = 0x1u8; cpu.w8(0x13u32.wrapping_add(cpu.esp), v); }
  pc = 0x41ac95; continue;
 }
 0x41ac95 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(0x10u32); cpu.ecx = v; }
  { cpu.sub32(cpu.ebp, cpu.edi); }
  { let v: u32 = cpu.ebp; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x41a991; continue; }
  pc = 0x41acaf; continue;
 }
 0x41acaf => {
  { let v: u8 = cpu.r8(0x13u32.wrapping_add(cpu.esp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x50u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 0x41acc8 => {
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u8 = (cpu.edx as u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x50u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041ace0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41ace0); }
 let mut pc: u32 = 0x41ace0;
 loop { match pc {
 0x41ace0 => {
  cpu.push(0x41ace5); f_0041acf0(cpu);
  pc = 0x41ad20; continue;
 }
 0x41ad20 => {
  { let v = 0x41ad30u32; cpu.push(v); }
  cpu.push(0x41ad2a); f_004c1bee(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041acf0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41acf0); }
 let mut pc: u32 = 0x41acf0;
 loop { match pc {
 0x41acf0 => {
  { let v = 0x14u32; cpu.push(v); }
  { let v = 0x41ad50u32; cpu.push(v); }
  { let v = 0x502078u32; cpu.push(v); }
  { let v = 0x4df1c8u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x4e06b0u32; cpu.push(v); }
  { let v: u32 = 0x502048u32; cpu.ecx = v; }
  cpu.push(0x41ad12); f_004242c0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041ad30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41ad30); }
 let mut pc: u32 = 0x41ad30;
 loop { match pc {
 0x41ad30 => {
  { let v: u8 = cpu.r8(0x502074u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x41ad4e; continue; }
  pc = 0x41ad3c; continue;
 }
 0x41ad3c => {
  { let v: u8 = (cpu.ecx as u8) | (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x502074u32, v); }
  { let v: u32 = 0x502048u32; cpu.ecx = v; }
  pc = 0x4243d0; continue;
 }
 0x41ad4e => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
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
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041ad50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41ad50); }
 let mut pc: u32 = 0x41ad50;
 loop { match pc {
 0x41ad50 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d1d33u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x14u32; cpu.push(v); }
  cpu.push(0x41ad6f); f_00424780(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.esi, cpu.edi); }
  { let v: u32 = cpu.edi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x41adab; continue; }
  pc = 0x41ad82; continue;
 }
 0x41ad82 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x41ad89); f_004247f0(cpu);
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x4d54d4u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41adab => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041adc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41adc0); }
 let mut pc: u32 = 0x41adc0;
 loop { match pc {
 0x41adc0 => {
  { let v: u32 = 0x502048u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041add0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41add0); }
 let mut pc: u32 = 0x41add0;
 loop { match pc {
 0x41add0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d1d74u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x4d54d4u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.ebp = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { pc = 0x41aeba; continue; }
  pc = 0x41ae11; continue;
 }
 0x41ae11 => {
  { let v = cpu.esi; cpu.push(v); }
  pc = 0x41ae12; continue;
 }
 0x41ae12 => {
  { cpu.sub32(cpu.ebp, cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41ae1b; continue; }
  pc = 0x41ae16; continue;
 }
 0x41ae16 => {
  { cpu.sub32(cpu.ebp, cpu.r32(0xcu32.wrapping_add(cpu.edi))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41ae2a; continue; }
  pc = 0x41ae1b; continue;
 }
 0x41ae1b => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x41ae27); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x41ae2a; continue;
 }
 0x41ae2a => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax).wrapping_add(cpu.ebp.wrapping_mul(4))); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  { let v: u32 = cpu.esi; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x41aeac; continue; }
  pc = 0x41ae39; continue;
 }
 0x41ae39 => {
  { let v: u32 = cpu.r32(0xacu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = 0x4u8; cpu.w8(0x24u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x41ae51; continue; }
  pc = 0x41ae48; continue;
 }
 0x41ae48 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41ae4e); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x41ae51; continue;
 }
 0x41ae51 => {
  { let v: u32 = cpu.ebx; cpu.w32(0xacu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xb0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xb4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  { let v: u8 = 0x3u8; cpu.w8(0x24u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x41ae78; continue; }
  pc = 0x41ae72; continue;
 }
 0x41ae72 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = 0x3u32; cpu.push(v); }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.push(0x41ae78); cpu.call(t);
  pc = 0x41ae78; continue;
 }
 0x41ae78 => {
  { let v: u32 = 0x50u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xa0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xa4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xa8u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = 0x2u8; cpu.w8(0x24u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x41ae97); f_00436830(cpu);
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x24u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x41aea3); f_00436830(cpu);
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x41aea9); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x41aeac; continue;
 }
 0x41aeac => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { cpu.sub32(cpu.ebp, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41ae12; continue; }
  pc = 0x41aeb9; continue;
 }
 0x41aeb9 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x41aeba; continue;
 }
 0x41aeba => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x20u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x41aece; continue; }
  pc = 0x41aec5; continue;
 }
 0x41aec5 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41aecb); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x41aece; continue;
 }
 0x41aece => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x41aee6); f_00437a70(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041af00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41af00); }
 let mut pc: u32 = 0x41af00;
 loop { match pc {
 0x41af00 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.ebp = v; }
  { cpu.sub32(cpu.ebp, cpu.esi); }
  if (cpu.sf != cpu.of) { pc = 0x41af42; continue; }
  pc = 0x41af12; continue;
 }
 0x41af12 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  pc = 0x41af16; continue;
 }
 0x41af16 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41af1f; continue; }
  pc = 0x41af1a; continue;
 }
 0x41af1a => {
  { cpu.sub32(cpu.esi, cpu.r32(0xcu32.wrapping_add(cpu.edi))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41af2e; continue; }
  pc = 0x41af1f; continue;
 }
 0x41af1f => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x41af2b); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x41af2e; continue;
 }
 0x41af2e => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.ecx = v; }
  { cpu.sub32(cpu.edx, cpu.r32(0x8u32.wrapping_add(cpu.ecx))); }
  if cpu.zf { pc = 0x41af4b; continue; }
  pc = 0x41af3d; continue;
 }
 0x41af3d => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebp); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41af16; continue; }
  pc = 0x41af42; continue;
 }
 0x41af42 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u8 = cpu.xor8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x41af4b => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x41af52); f_0041a930(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041af60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41af60); }
 let mut pc: u32 = 0x41af60;
 loop { match pc {
 0x41af60 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d1dacu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.esi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.esi); }
  if (cpu.sf != cpu.of) { pc = 0x41afba; continue; }
  pc = 0x41af8a; continue;
 }
 0x41af8a => {
  { cpu.sub32(cpu.esi, cpu.ebp); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41af93; continue; }
  pc = 0x41af8e; continue;
 }
 0x41af8e => {
  { cpu.sub32(cpu.esi, cpu.r32(0xcu32.wrapping_add(cpu.edi))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41afa2; continue; }
  pc = 0x41af93; continue;
 }
 0x41af93 => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x41af9f); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x41afa2; continue;
 }
 0x41afa2 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x8u32.wrapping_add(cpu.ecx))); }
  if cpu.zf { pc = 0x41b019; continue; }
  pc = 0x41afb5; continue;
 }
 0x41afb5 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41af8a; continue; }
  pc = 0x41afba; continue;
 }
 0x41afba => {
  { let v = 0xb8u32; cpu.push(v); }
  cpu.push(0x41afc4); f_004c2090(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.esi, cpu.ebp); }
  { let v: u32 = cpu.ebp; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x41b028; continue; }
  pc = 0x41afd5; continue;
 }
 0x41afd5 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x41afe1); f_00435a20(cpu);
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = 0x50u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u8 = 0x1u8; cpu.w8(0x20u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x41aff3); f_00435a20(cpu);
  { let v: u32 = cpu.ebp; cpu.w32(0xa0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0xa4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0xa8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0xacu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0xb0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0xb4u32.wrapping_add(cpu.esi), v); }
  pc = 0x41b02a; continue;
 }
 0x41b019 => {
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x41b0d6; continue;
 }
 0x41b028 => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x41b02a; continue;
 }
 0x41b02a => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x8u32); cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x41b04f; continue; }
  pc = 0x41b03c; continue;
 }
 0x41b03c => {
  { let v = 0x28u32; cpu.push(v); }
  { let v: u32 = 0xau32; cpu.w32(0x8u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x41b04a); f_004c2090(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x41b04f; continue;
 }
 0x41b04f => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if !cpu.zf { pc = 0x41b0bb; continue; }
  pc = 0x41b059; continue;
 }
 0x41b059 => {
  { let v: u32 = cpu.eax.wrapping_add(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x41b068; continue; }
  pc = 0x41b05f; continue;
 }
 0x41b05f => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x41b066); f_0049a160(cpu);
  pc = 0x41b0bb; continue;
 }
 0x41b068 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edi), v); }
  { cpu.sub32(cpu.ebx, cpu.ebp); }
  if !cpu.zf { pc = 0x41b081; continue; }
  pc = 0x41b071; continue;
 }
 0x41b071 => {
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41b07a); f_004c2090(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x41b0bb; continue;
 }
 0x41b081 => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (cpu.sf == cpu.of) { pc = 0x41b088; continue; }
  pc = 0x41b085; continue;
 }
 0x41b085 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.edi), v); }
  pc = 0x41b088; continue;
 }
 0x41b088 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x41b094); f_004c2090(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.ebp); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41b0b2; continue; }
  pc = 0x41b0a2; continue;
 }
 0x41b0a2 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x41b0a2; continue; }
  pc = 0x41b0b2; continue;
 }
 0x41b0b2 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x41b0b8); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x41b0bb; continue;
 }
 0x41b0bb => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  pc = 0x41b0d6; continue;
 }
 0x41b0d6 => {
  cpu.push(0x41b0db); f_0041a4d0(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041b0f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41b0f0); }
 let mut pc: u32 = 0x41b0f0;
 loop { match pc {
 0x41b0f0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.esi); }
  if (cpu.sf != cpu.of) { pc = 0x41b132; continue; }
  pc = 0x41b102; continue;
 }
 0x41b102 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  pc = 0x41b106; continue;
 }
 0x41b106 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41b10f; continue; }
  pc = 0x41b10a; continue;
 }
 0x41b10a => {
  { cpu.sub32(cpu.esi, cpu.r32(0xcu32.wrapping_add(cpu.edi))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41b11e; continue; }
  pc = 0x41b10f; continue;
 }
 0x41b10f => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x41b11b); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x41b11e; continue;
 }
 0x41b11e => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.ecx = v; }
  { cpu.sub32(cpu.edx, cpu.r32(0x8u32.wrapping_add(cpu.ecx))); }
  if cpu.zf { pc = 0x41b13b; continue; }
  pc = 0x41b12d; continue;
 }
 0x41b12d => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41b106; continue; }
  pc = 0x41b132; continue;
 }
 0x41b132 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u8 = cpu.xor8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 0x41b13b => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41b145); f_0041a6f0(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041b180(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41b180); }
 let mut pc: u32 = 0x41b180;
 loop { match pc {
 0x41b180 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d1dd6u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x41b1bf; continue; }
  pc = 0x41b1a6; continue;
 }
 0x41b1a6 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x41b1b2; continue; }
  pc = 0x41b1ac; continue;
 }
 0x41b1ac => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = 0x3u32; cpu.push(v); }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(0x41b1b2); cpu.call(t);
  pc = 0x41b1b2; continue;
 }
 0x41b1b2 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x41b312; continue;
 }
 0x41b1bf => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ebp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { cpu.sub32(cpu.ebp, cpu.ebx); }
  { let v: u32 = cpu.ebp; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x41b208; continue; }
  pc = 0x41b1cc; continue;
 }
 0x41b1cc => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 4u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x41b1da); f_004c2090(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = cpu.ebx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x41b201; continue; }
  pc = 0x41b1e9; continue;
 }
 0x41b1e9 => {
  { let v = 0x4a4940u32; cpu.push(v); }
  { let v = 0x41b390u32; cpu.push(v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax); cpu.ebx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x10u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x41b201); f_004c2140(cpu);
  pc = 0x41b201; continue;
 }
 0x41b201 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x41b312; continue;
 }
 0x41b208 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x41b212; continue; }
  pc = 0x41b20f; continue;
 }
 0x41b20f => {
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x41b212; continue;
 }
 0x41b212 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 4u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x4u32); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x41b223); f_004c2090(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = 0x1u32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x41b24e; continue; }
  pc = 0x41b236; continue;
 }
 0x41b236 => {
  { let v = 0x4a4940u32; cpu.push(v); }
  { let v = 0x41b390u32; cpu.push(v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax); cpu.ebx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x10u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x41b24e); f_004c2140(cpu);
  pc = 0x41b24e; continue;
 }
 0x41b24e => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = cpu.ebx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41b305; continue; }
  pc = 0x41b269; continue;
 }
 0x41b269 => {
  { let v: u32 = cpu.ebp.wrapping_add(0xcu32); cpu.ebp = v; }
  pc = 0x41b26c; continue;
 }
 0x41b26c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.ecx); }
  if cpu.zf { pc = 0x41b2e7; continue; }
  pc = 0x41b27c; continue;
 }
 0x41b27c => {
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x41b2b3; continue; }
  pc = 0x41b280; continue;
 }
 0x41b280 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if !cpu.zf { pc = 0x41b29b; continue; }
  pc = 0x41b287; continue;
 }
 0x41b287 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.edi)), cpu.eax); }
  if !cpu.zf { pc = 0x41b295; continue; }
  pc = 0x41b28c; continue;
 }
 0x41b28c => {
  { let v: u32 = 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  pc = 0x41b2b3; continue;
 }
 0x41b295 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  pc = 0x41b29b; continue;
 }
 0x41b29b => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x41b2b3; continue;
 }
 0x41b2b3 => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  if cpu.zf { pc = 0x41b2e7; continue; }
  pc = 0x41b2ba; continue;
 }
 0x41b2ba => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x41b2cc; continue; }
  pc = 0x41b2c1; continue;
 }
 0x41b2c1 => {
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  pc = 0x41b2e7; continue;
 }
 0x41b2cc => {
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x41b2e7; continue;
 }
 0x41b2e7 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x10u32); cpu.ebx = v; }
  { let v: u32 = cpu.ebp.wrapping_add(0x10u32); cpu.ebp = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { pc = 0x41b26c; continue; }
  pc = 0x41b301; continue;
 }
 0x41b301 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  pc = 0x41b305; continue;
 }
 0x41b305 => {
  { cpu.and32(cpu.ebp, cpu.ebp); }
  if cpu.zf { pc = 0x41b312; continue; }
  pc = 0x41b309; continue;
 }
 0x41b309 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = 0x3u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.push(0x41b312); cpu.call(t);
  pc = 0x41b312; continue;
 }
 0x41b312 => {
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
pub fn f_0041b330(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41b330); }
 let mut pc: u32 = 0x41b330;
 loop { match pc {
 0x41b330 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { cpu.and8((cpu.ebx as u8), 0x2u8); }
  if cpu.zf { pc = 0x41b368; continue; }
  pc = 0x41b33d; continue;
 }
 0x41b33d => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v = 0x4a4940u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x10u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x41b352); f_004c21c2(cpu);
  { cpu.and8((cpu.ebx as u8), 0x1u8); }
  if cpu.zf { pc = 0x41b360; continue; }
  pc = 0x41b357; continue;
 }
 0x41b357 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x41b35d); f_004c2085(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x41b360; continue;
 }
 0x41b360 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x41b368 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x41b36f); f_004a4940(cpu);
  { cpu.and8((cpu.ebx as u8), 0x1u8); }
  if cpu.zf { pc = 0x41b37d; continue; }
  pc = 0x41b374; continue;
 }
 0x41b374 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x41b37a); f_004c2085(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x41b37d; continue;
 }
 0x41b37d => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041b390(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41b390); }
 let mut pc: u32 = 0x41b390;
 loop { match pc {
 0x41b390 => {
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x41b397); f_0041b3a0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041b3a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41b3a0); }
 let mut pc: u32 = 0x41b3a0;
 loop { match pc {
 0x41b3a0 => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x4d5678u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if cpu.zf { pc = 0x41b3f6; continue; }
  pc = 0x41b3c5; continue;
 }
 0x41b3c5 => {
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x41b3db; continue; }
  pc = 0x41b3cf; continue;
 }
 0x41b3cf => {
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x41b3db => {
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x41b3f6; continue;
 }
 0x41b3f6 => {
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041b400(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41b400); }
 let mut pc: u32 = 0x41b400;
 loop { match pc {
 0x41b400 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x7u32; cpu.push(v); }
  { let v = 0xc4u32; cpu.push(v); }
  cpu.push(0x41b40d); f_00438eb0(cpu);
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = 0x31u32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { cpu.stos(4, true); }
  { let v: u32 = 0x8u32; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { cpu.stos(4, true); }
  { let v: u32 = 0x20u32; cpu.ecx = v; }
  { let v: u32 = 0x20u32.wrapping_add(cpu.edx); cpu.edi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { cpu.stos(4, true); }
  { let v: u32 = cpu.eax; cpu.w32(0xc0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x3f800000u32; cpu.w32(0xa0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041b450(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41b450); }
 let mut pc: u32 = 0x41b450;
 loop { match pc {
 0x41b450 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x7u32; cpu.push(v); }
  { let v = 0x30u32; cpu.push(v); }
  cpu.push(0x41b45b); f_00438eb0(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = 0xcu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { cpu.stos(4, true); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x2cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  if cpu.zf { pc = 0x41b490; continue; }
  pc = 0x41b47f; continue;
 }
 0x41b47f => {
  { let v = 0x20u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x41b488); f_004c2670(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41b490 => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041b4a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41b4a0); }
 let mut pc: u32 = 0x41b4a0;
 loop { match pc {
 0x41b4a0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x41b4dc; continue; }
  pc = 0x41b4ac; continue;
 }
 0x41b4ac => {
  { let v: u32 = cpu.r32(0xbcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x41b4d2; continue; }
  pc = 0x41b4b6; continue;
 }
 0x41b4b6 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xbcu32.wrapping_add(cpu.esi), v); }
  cpu.push(0x41b4c5); f_00438de0(cpu);
  { let v: u32 = cpu.r32(0xbcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x41b4b6; continue; }
  pc = 0x41b4d2; continue;
 }
 0x41b4d2 => {
  { let v: u32 = cpu.r32(0xc0u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x41b4ac; continue; }
  pc = 0x41b4dc; continue;
 }
 0x41b4dc => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041b4e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41b4e0); }
 let mut pc: u32 = 0x41b4e0;
 loop { match pc {
 0x41b4e0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x41b4ec); f_0041b4a0(cpu);
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x41b501; continue; }
  pc = 0x41b4f8; continue;
 }
 0x41b4f8 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41b4fe); f_00438de0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x41b501; continue;
 }
 0x41b501 => {
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x41b51f; continue; }
  pc = 0x41b508; continue;
 }
 0x41b508 => {
  { let v = cpu.esi; cpu.push(v); }
  pc = 0x41b509; continue;
 }
 0x41b509 => {
  { let v: u32 = cpu.r32(0xc0u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41b515); f_00438de0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  if !cpu.zf { pc = 0x41b509; continue; }
  pc = 0x41b51e; continue;
 }
 0x41b51e => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x41b51f; continue;
 }
 0x41b51f => {
  { let v: u32 = cpu.ebx; cpu.w32(0x24u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x20u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x28u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x2cu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041b530(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41b530); }
 let mut pc: u32 = 0x41b530;
 loop { match pc {
 0x41b530 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x41b53b); f_0041b4e0(cpu);
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x41b541); f_00438de0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041b550(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41b550); }
 let mut pc: u32 = 0x41b550;
 loop { match pc {
 0x41b550 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x41b6fa; continue; }
  pc = 0x41b55f; continue;
 }
 0x41b55f => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x41b6fa; continue; }
  pc = 0x41b56b; continue;
 }
 0x41b56b => {
  { let v: u32 = 0x1u32; cpu.ebx = v; }
  pc = 0x41b570; continue;
 }
 0x41b570 => {
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41b57b); f_0043d660(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x41b6fa; continue; }
  pc = 0x41b588; continue;
 }
 0x41b588 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.esi)), 0x0u8); }
  if cpu.zf { pc = 0x41b6fa; continue; }
  pc = 0x41b591; continue;
 }
 0x41b591 => {
  { let v = 0x4e0f14u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x41b59c); f_004c3c10(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x41b5ab; continue; }
  pc = 0x41b5a3; continue;
 }
 0x41b5a3 => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0xa4u32.wrapping_add(cpu.edi), v); }
  pc = 0x41b570; continue;
 }
 0x41b5ab => {
  { let v = 0x4e0f0cu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x41b5b6); f_004c3c10(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x41b5c5; continue; }
  pc = 0x41b5bd; continue;
 }
 0x41b5bd => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0xa5u32.wrapping_add(cpu.edi), v); }
  pc = 0x41b570; continue;
 }
 0x41b5c5 => {
  { let v = 0x4e0f04u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x41b5d0); f_004c3c10(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x41b62c; continue; }
  pc = 0x41b5d7; continue;
 }
 0x41b5d7 => {
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x41b5e2); f_0043d660(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x41b6fa; continue; }
  pc = 0x41b5ed; continue;
 }
 0x41b5ed => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); }
  if cpu.zf { pc = 0x41b6fa; continue; }
  pc = 0x41b5f6; continue;
 }
 0x41b5f6 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41b5fc); f_004c25ec(cpu);
  { let a = cpu.st(0); let b = cpu.rf32(0x4d5338u32); cpu.fcom(a, b);  }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x41b617; continue; }
  pc = 0x41b60c; continue;
 }
 0x41b60c => {
  { let v = cpu.st(0); cpu.wf32(0xa8u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  pc = 0x41b570; continue;
 }
 0x41b617 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x4e0edcu32; cpu.push(v); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  cpu.push(0x41b624); f_0042d110(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x41b570; continue;
 }
 0x41b62c => {
  { let v = 0x4e0ed4u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x41b637); f_004c3c10(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x41b688; continue; }
  pc = 0x41b63e; continue;
 }
 0x41b63e => {
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x41b649); f_0043d660(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x41b6fa; continue; }
  pc = 0x41b654; continue;
 }
 0x41b654 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); }
  if cpu.zf { pc = 0x41b6fa; continue; }
  pc = 0x41b65d; continue;
 }
 0x41b65d => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41b663); f_004c2511(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41b675; continue; }
  pc = 0x41b66a; continue;
 }
 0x41b66a => {
  { let v: u32 = cpu.eax; cpu.w32(0xacu32.wrapping_add(cpu.edi), v); }
  pc = 0x41b570; continue;
 }
 0x41b675 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x4e0ea8u32; cpu.push(v); }
  cpu.push(0x41b680); f_0042d110(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x41b570; continue;
 }
 0x41b688 => {
  { let v = 0x4e0ea0u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x41b693); f_004c3c10(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x41b6e7; continue; }
  pc = 0x41b69a; continue;
 }
 0x41b69a => {
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41b6a5); f_0043d660(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x41b6fa; continue; }
  pc = 0x41b6ac; continue;
 }
 0x41b6ac => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); }
  if cpu.zf { pc = 0x41b6fa; continue; }
  pc = 0x41b6b1; continue;
 }
 0x41b6b1 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41b6b7); f_004c25ec(cpu);
  { let a = cpu.st(0); let b = cpu.rf32(0x4d5338u32); cpu.fcom(a, b);  }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x41b6d2; continue; }
  pc = 0x41b6c7; continue;
 }
 0x41b6c7 => {
  { let v = cpu.st(0); cpu.wf32(0xa0u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  pc = 0x41b570; continue;
 }
 0x41b6d2 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x4e0e78u32; cpu.push(v); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  cpu.push(0x41b6df); f_0042d110(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x41b570; continue;
 }
 0x41b6e7 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x4e0e58u32; cpu.push(v); }
  cpu.push(0x41b6f2); f_0042d110(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x41b570; continue;
 }
 0x41b6fa => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041b700(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41b700); }
 let mut pc: u32 = 0x41b700;
 loop { match pc {
 0x41b700 => {
  { let v = 0x7u32; cpu.push(v); }
  { let v = 0x14u32; cpu.push(v); }
  cpu.push(0x41b709); f_00438eb0(cpu);
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.edx), v); }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.edx), v); }
  if cpu.zf { pc = 0x41b72e; continue; }
  pc = 0x41b722; continue;
 }
 0x41b722 => {
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.eax), v); }
  pc = 0x41b72e; continue;
 }
 0x41b72e => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041b730(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41b730); }
 let mut pc: u32 = 0x41b730;
 loop { match pc {
 0x41b730 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x41b751; continue; }
  pc = 0x41b738; continue;
 }
 0x41b738 => {
  { let v: u32 = cpu.r32(0xbcu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x41b751; continue; }
  pc = 0x41b742; continue;
 }
 0x41b742 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  pc = 0x41b746; continue;
 }
 0x41b746 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), cpu.ecx); }
  if cpu.zf { pc = 0x41b753; continue; }
  pc = 0x41b74a; continue;
 }
 0x41b74a => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x41b746; continue; }
  pc = 0x41b751; continue;
 }
 0x41b751 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x41b753; continue;
 }
 0x41b753 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041b760(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41b760); }
 let mut pc: u32 = 0x41b760;
 loop { match pc {
 0x41b760 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x41b76f; continue; }
  pc = 0x41b76c; continue;
 }
 0x41b76c => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41b76f => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, 0xffffffffu32); }
  if cpu.zf { pc = 0x41b7b7; continue; }
  pc = 0x41b778; continue;
 }
 0x41b778 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x41b77f); f_0041b730(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x41b79a; continue; }
  pc = 0x41b786; continue;
 }
 0x41b786 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x4e0f1cu32; cpu.push(v); }
  cpu.push(0x41b792); f_0042d110(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41b79a => {
  cpu.push(0x41b79f); f_0041b700(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x41b7a6; continue; }
  pc = 0x41b7a3; continue;
 }
 0x41b7a3 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41b7a6 => {
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xbcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xbcu32.wrapping_add(cpu.esi), v); }
  pc = 0x41b7b7; continue;
 }
 0x41b7b7 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041b7c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41b7c0); }
 let mut pc: u32 = 0x41b7c0;
 loop { match pc {
 0x41b7c0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.sub32(cpu.ebp, cpu.ebx); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.zf { pc = 0x41b7d5; continue; }
  pc = 0x41b7ce; continue;
 }
 0x41b7ce => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41b7d5 => {
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if !cpu.zf { pc = 0x41b841; continue; }
  pc = 0x41b7da; continue;
 }
 0x41b7da => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x41b7e5); f_0041c0a0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x41b871; continue; }
  pc = 0x41b7f0; continue;
 }
 0x41b7f0 => {
  { let v: u32 = 0x20u32.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  pc = 0x41b7f7; continue;
 }
 0x41b7f7 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), cpu.r8(0x0u32.wrapping_add(cpu.esi))); }
  if !cpu.zf { pc = 0x41b81b; continue; }
  pc = 0x41b7ff; continue;
 }
 0x41b7ff => {
  { cpu.sub8((cpu.ecx as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x41b817; continue; }
  pc = 0x41b803; continue;
 }
 0x41b803 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), cpu.r8(0x1u32.wrapping_add(cpu.esi))); }
  if !cpu.zf { pc = 0x41b81b; continue; }
  pc = 0x41b80d; continue;
 }
 0x41b80d => {
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.sub8((cpu.ecx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x41b7f7; continue; }
  pc = 0x41b817; continue;
 }
 0x41b817 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x41b820; continue;
 }
 0x41b81b => {
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x41b820; continue;
 }
 0x41b820 => {
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x41b837; continue; }
  pc = 0x41b824; continue;
 }
 0x41b824 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4e0f68u32; cpu.push(v); }
  cpu.push(0x41b834); f_0042d2a0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x41b837; continue;
 }
 0x41b837 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41b841 => {
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x41b871; continue; }
  pc = 0x41b848; continue;
 }
 0x41b848 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x41b860); f_004c28b0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x41b837; continue; }
  pc = 0x41b867; continue;
 }
 0x41b867 => {
  { let v: u32 = cpu.r32(0xc0u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if !cpu.zf { pc = 0x41b848; continue; }
  pc = 0x41b871; continue;
 }
 0x41b871 => {
  cpu.push(0x41b876); f_0041b400(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if !cpu.zf { pc = 0x41b889; continue; }
  pc = 0x41b87c; continue;
 }
 0x41b87c => {
  { let v = 0x4e0f48u32; cpu.push(v); }
  cpu.push(0x41b886); f_00457f40(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x41b889; continue;
 }
 0x41b889 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = 0x1fu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x41b896); f_004c2670(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x41b89b; continue;
 }
 0x41b89b => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.esi.wrapping_mul(1))) as i8 as i32 as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41b8a5); f_004c276e(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.edi, 0x20u32); }
  if (cpu.sf != cpu.of) { pc = 0x41b89b; continue; }
  pc = 0x41b8b1; continue;
 }
 0x41b8b1 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = 0x7fu32; cpu.push(v); }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x41b8c1); f_004c2670(cpu);
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0xa4u32.wrapping_add(cpu.esi), v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0xa5u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xa8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0xacu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xb0u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0xb4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xb8u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x41b8fa); f_0041b550(cpu);
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x24u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xc0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x2cu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041b920(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41b920); }
 let mut pc: u32 = 0x41b920;
 loop { match pc {
 0x41b920 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x14u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.sub32(cpu.esi, cpu.ecx); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x41bac3; continue; }
  pc = 0x41b936; continue;
 }
 0x41b936 => {
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.esi)), cpu.ecx); }
  if cpu.zf { pc = 0x41bac3; continue; }
  pc = 0x41b93f; continue;
 }
 0x41b93f => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x2cu32.wrapping_add(cpu.esi), v); }
  if cpu.zf { pc = 0x41b95c; continue; }
  pc = 0x41b953; continue;
 }
 0x41b953 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41b959); f_00438de0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x41b95c; continue;
 }
 0x41b95c => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.ebp = v; }
  { let v = 0x7u32; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebp.wrapping_mul(4)); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x41b96e); f_00438eb0(cpu);
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x28u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.stos(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.stos(1, true); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub32(cpu.ebp, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41bab6; continue; }
  pc = 0x41b99c; continue;
 }
 0x41b99c => {
  { let v: u32 = cpu.ebp; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  pc = 0x41b9a6; continue;
 }
 0x41b9a2 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  pc = 0x41b9a6; continue;
 }
 0x41b9a6 => {
  { let v: u32 = cpu.r32(0xc0u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.ebp = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x41b9e5; continue; }
  pc = 0x41b9b2; continue;
 }
 0x41b9b2 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x41b9c6); f_004c28b0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x41b9d3; continue; }
  pc = 0x41b9cd; continue;
 }
 0x41b9cd => {
  { let v: u32 = cpu.ebx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.ebp = v; }
  pc = 0x41b9d3; continue;
 }
 0x41b9d3 => {
  { let v: u32 = cpu.esi; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xc0u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x41b9b2; continue; }
  pc = 0x41b9df; continue;
 }
 0x41b9df => {
  { cpu.sub32(cpu.ebp, cpu.r32(0x10u32.wrapping_add(cpu.esp))); }
  if !cpu.zf { pc = 0x41b9f1; continue; }
  pc = 0x41b9e5; continue;
 }
 0x41b9e5 => {
  { let v: u32 = cpu.r32(0xc0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x41ba01; continue;
 }
 0x41b9f1 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xc0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xc0u32.wrapping_add(cpu.edx), v); }
  pc = 0x41ba01; continue;
 }
 0x41ba01 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x41ba7d; continue; }
  pc = 0x41ba09; continue;
 }
 0x41ba09 => {
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x41ba1d); f_004c28b0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x41ba7d; continue; }
  pc = 0x41ba24; continue;
 }
 0x41ba24 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = 0x20u32.wrapping_add(cpu.ebp); cpu.esi = v; }
  { let v: u32 = 0x20u32.wrapping_add(cpu.edi); cpu.eax = v; }
  pc = 0x41ba2e; continue;
 }
 0x41ba2e => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x41ba56; continue; }
  pc = 0x41ba38; continue;
 }
 0x41ba38 => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x41ba52; continue; }
  pc = 0x41ba3c; continue;
 }
 0x41ba3c => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x41ba56; continue; }
  pc = 0x41ba48; continue;
 }
 0x41ba48 => {
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x41ba2e; continue; }
  pc = 0x41ba52; continue;
 }
 0x41ba52 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x41ba5b; continue;
 }
 0x41ba56 => {
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x41ba5b; continue;
 }
 0x41ba5b => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x41ba72; continue; }
  pc = 0x41ba5f; continue;
 }
 0x41ba5f => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x4e0f68u32; cpu.push(v); }
  cpu.push(0x41ba6f); f_0042d2a0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x41ba72; continue;
 }
 0x41ba72 => {
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x41ba78); f_00438de0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x41baa1; continue;
 }
 0x41ba7d => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0xfffffffcu32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xc0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x2cu32.wrapping_add(cpu.eax), v); }
  pc = 0x41baa1; continue;
 }
 0x41baa1 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x41b9a2; continue; }
  pc = 0x41bab0; continue;
 }
 0x41bab0 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x41bab6; continue;
 }
 0x41bab6 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x24u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x41bac3; continue;
 }
 0x41bac3 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041bad0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41bad0); }
 let mut pc: u32 = 0x41bad0;
 loop { match pc {
 0x41bad0 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0xffffffffu32); }
  if cpu.zf { pc = 0x41bbfb; continue; }
  pc = 0x41badd; continue;
 }
 0x41badd => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x41bbfb; continue; }
  pc = 0x41baea; continue;
 }
 0x41baea => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41bbfb; continue; }
  pc = 0x41baf5; continue;
 }
 0x41baf5 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  pc = 0x41bb08; continue;
 }
 0x41bb08 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x41bb19); f_0041bc00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x41bb81; continue; }
  pc = 0x41bb20; continue;
 }
 0x41bb20 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.eax = v; }
  { let v: u8 = cpu.r8(0xa5u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x41bbe5; continue; }
  pc = 0x41bb34; continue;
 }
 0x41bb34 => {
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.edi = v; }
  cpu.push(0x41bb3e); f_0045a670(cpu);
  { let v: u32 = cpu.eax.wrapping_sub(cpu.r32(0xb8u32.wrapping_add(cpu.edi))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x1cu32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf64(0x4d5680u32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0xa8u32.wrapping_add(cpu.edi)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.fcom(a, b); cpu.fpop(); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x41bbe5; continue; }
  pc = 0x41bb65; continue;
 }
 0x41bb65 => {
  { let v: u32 = cpu.r32(0xacu32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x41bb78; continue; }
  pc = 0x41bb70; continue;
 }
 0x41bb70 => {
  { cpu.sub32(cpu.r32(0xb0u32.wrapping_add(cpu.edi)), cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x41bbe5; continue; }
  pc = 0x41bb78; continue;
 }
 0x41bb78 => {
  { let v: u8 = 0x0u8; cpu.w8(0xb4u32.wrapping_add(cpu.edi), v); }
  pc = 0x41bbe5; continue;
 }
 0x41bb81 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41bb8e); f_0041b730(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x41bbe5; continue; }
  pc = 0x41bb97; continue;
 }
 0x41bb97 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.edx = v; }
  { let v: u8 = cpu.r8(0xa5u32.wrapping_add(cpu.edx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if !cpu.zf { pc = 0x41bbe5; continue; }
  pc = 0x41bba7; continue;
 }
 0x41bba7 => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ebx = v; }
  cpu.push(0x41bbb1); f_0045a670(cpu);
  { let v: u32 = cpu.eax.wrapping_sub(cpu.r32(0xcu32.wrapping_add(cpu.edi))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x1cu32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf64(0x4d5680u32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0xa8u32.wrapping_add(cpu.ebx)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.fcom(a, b); cpu.fpop(); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x41bbe5; continue; }
  pc = 0x41bbd1; continue;
 }
 0x41bbd1 => {
  { let v: u32 = cpu.r32(0xacu32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0xffffffffu32); }
  if cpu.zf { pc = 0x41bbe1; continue; }
  pc = 0x41bbdc; continue;
 }
 0x41bbdc => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.edi)), cpu.ebx); }
  if (cpu.sf == cpu.of) { pc = 0x41bbe5; continue; }
  pc = 0x41bbe1; continue;
 }
 0x41bbe1 => {
  { let v: u8 = 0x0u8; cpu.w8(0x8u32.wrapping_add(cpu.edi), v); }
  pc = 0x41bbe5; continue;
 }
 0x41bbe5 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esi, 0x4u32); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x41bb08; continue; }
  pc = 0x41bbf7; continue;
 }
 0x41bbf7 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x41bbfb; continue;
 }
 0x41bbfb => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041bc00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41bc00); }
 let mut pc: u32 = 0x41bc00;
 loop { match pc {
 0x41bc00 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esp)), 0xffffffffu32); }
  if cpu.zf { pc = 0x41bc18; continue; }
  pc = 0x41bc07; continue;
 }
 0x41bc07 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0xa4u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x41bc18; continue; }
  pc = 0x41bc15; continue;
 }
 0x41bc15 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41bc18 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041bc20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41bc20); }
 let mut pc: u32 = 0x41bc20;
 loop { match pc {
 0x41bc20 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0xffffffffu32); }
  if cpu.zf { pc = 0x41bcc6; continue; }
  pc = 0x41bc2d; continue;
 }
 0x41bc2d => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x41bcc6; continue; }
  pc = 0x41bc3a; continue;
 }
 0x41bc3a => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ecx); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41bcc1; continue; }
  pc = 0x41bc49; continue;
 }
 0x41bc49 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  pc = 0x41bc5e; continue;
 }
 0x41bc5e => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x41bc6b); f_0041bc00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x41bc84; continue; }
  pc = 0x41bc72; continue;
 }
 0x41bc72 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.eax = v; }
  { let v: u8 = cpu.r8(0xb4u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x41bcb7; continue; }
  pc = 0x41bc82; continue;
 }
 0x41bc82 => {
  pc = 0x41bcb3; continue;
 }
 0x41bc84 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x41bc91); f_0041b730(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x41bcac; continue; }
  pc = 0x41bc98; continue;
 }
 0x41bc98 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x41bca5); f_0041b760(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x41bcb7; continue; }
  pc = 0x41bcac; continue;
 }
 0x41bcac => {
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x41bcb7; continue; }
  pc = 0x41bcb3; continue;
 }
 0x41bcb3 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x18u32.wrapping_add(cpu.esp))); cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  pc = 0x41bcb7; continue;
 }
 0x41bcb7 => {
  { let v: u32 = cpu.add32(cpu.esi, 0x4u32); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  if !cpu.zf { pc = 0x41bc5e; continue; }
  pc = 0x41bcbd; continue;
 }
 0x41bcbd => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x41bcc1; continue;
 }
 0x41bcc1 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41bcc6 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041bcd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41bcd0); }
 let mut pc: u32 = 0x41bcd0;
 loop { match pc {
 0x41bcd0 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x41bcf0); f_0041c240(cpu);
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x41bd3a; continue; }
  pc = 0x41bcfc; continue;
 }
 0x41bcfc => {
  { cpu.sub32(cpu.eax, cpu.r32(0xcu32.wrapping_add(cpu.esp))); }
  if !cpu.zf { pc = 0x41bd3a; continue; }
  pc = 0x41bd02; continue;
 }
 0x41bd02 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x18u32.wrapping_add(cpu.esp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xb4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xb8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xb0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x41bd3a; continue;
 }
 0x41bd3a => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041bd40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41bd40); }
 let mut pc: u32 = 0x41bd40;
 loop { match pc {
 0x41bd40 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x41bd60); f_0041c240(cpu);
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x41bdb7; continue; }
  pc = 0x41bd6c; continue;
 }
 0x41bd6c => {
  { cpu.sub32(cpu.eax, cpu.r32(0xcu32.wrapping_add(cpu.esp))); }
  if !cpu.zf { pc = 0x41bdb7; continue; }
  pc = 0x41bd72; continue;
 }
 0x41bd72 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.edx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x41bd84); f_0041b730(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x41bd9f; continue; }
  pc = 0x41bd8b; continue;
 }
 0x41bd8b => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x41bd9c); f_0041b760(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x41bd9f; continue;
 }
 0x41bd9f => {
  { let v: u8 = cpu.r8(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x41bdb7; continue;
 }
 0x41bdb7 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041bdc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41bdc0); }
 let mut pc: u32 = 0x41bdc0;
 loop { match pc {
 0x41bdc0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if cpu.zf { pc = 0x41bf15; continue; }
  pc = 0x41bdd5; continue;
 }
 0x41bdd5 => {
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x41bdef); f_0041c240(cpu);
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { cpu.sub32(cpu.ecx, 0xffffffffu32); }
  if cpu.zf { pc = 0x41bf15; continue; }
  pc = 0x41bdff; continue;
 }
 0x41bdff => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x41bf15; continue; }
  pc = 0x41be0c; continue;
 }
 0x41be0c => {
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebx.wrapping_sub(cpu.ecx); cpu.ebx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x41be22); f_0041bc20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x41be5e; continue; }
  pc = 0x41be2d; continue;
 }
 0x41be2d => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x41be3e); f_0041bad0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x41be4f); f_0041bc20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x20u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x41bf15; continue; }
  pc = 0x41be5e; continue;
 }
 0x41be5e => {
  { cpu.sub32(cpu.r32(0x28u32.wrapping_add(cpu.esp)), cpu.edi); }
  if cpu.zf { pc = 0x41bfa2; continue; }
  pc = 0x41be68; continue;
 }
 0x41be68 => {
  cpu.push(0x41be6d); f_0041c170(cpu);
  { let v = cpu.st(0) * (cpu.r32(0x24u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf64(0x4d5688u32); cpu.set_st(0, v); }
  cpu.push(0x41be7c); f_004c22b8(cpu);
  { cpu.sub32(cpu.ebx, cpu.edi); }
  { let v: u32 = cpu.eax; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41bf15; continue; }
  pc = 0x41be8c; continue;
 }
 0x41be8c => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edx.wrapping_mul(1)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x41bea0); f_0041bc00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x41bed3; continue; }
  pc = 0x41bea7; continue;
 }
 0x41bea7 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0xb4u32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if !cpu.zf { pc = 0x41bf0c; continue; }
  pc = 0x41bebe; continue;
 }
 0x41bebe => {
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.sub32(cpu.edx, cpu.ecx); }
  if cpu.zf { pc = 0x41bf1f; continue; }
  pc = 0x41beca; continue;
 }
 0x41beca => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  pc = 0x41bf0c; continue;
 }
 0x41bed3 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41bee7); f_0041b730(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x41bf08; continue; }
  pc = 0x41bef0; continue;
 }
 0x41bef0 => {
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if !cpu.zf { pc = 0x41bf08; continue; }
  pc = 0x41bef7; continue;
 }
 0x41bef7 => {
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if cpu.zf { pc = 0x41bf78; continue; }
  pc = 0x41bf03; continue;
 }
 0x41bf03 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  pc = 0x41bf08; continue;
 }
 0x41bf08 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  pc = 0x41bf0c; continue;
 }
 0x41bf0c => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if (cpu.sf != cpu.of) { pc = 0x41be8c; continue; }
  pc = 0x41bf15; continue;
 }
 0x41bf15 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41bf1f => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u8 = 0x1u8; cpu.w8(0xb4u32.wrapping_add(cpu.ecx), v); }
  cpu.push(0x41bf34); f_0045a670(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edx.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xb8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edx.wrapping_mul(1)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xb0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.edx); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edi.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x20u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41bf78 => {
  { let v: u8 = 0x1u8; cpu.w8(0x8u32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x41bf81); f_0045a670(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.edi.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x20u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41bfa2 => {
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41bf15; continue; }
  pc = 0x41bfaa; continue;
 }
 0x41bfaa => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41bfbe); f_0041bc00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x41bfde; continue; }
  pc = 0x41bfc5; continue;
 }
 0x41bfc5 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0xb4u32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x41c015; continue; }
  pc = 0x41bfdc; continue;
 }
 0x41bfdc => {
  pc = 0x41c006; continue;
 }
 0x41bfde => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edx.wrapping_mul(1)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x41bff2); f_0041b730(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x41c002; continue; }
  pc = 0x41bffb; continue;
 }
 0x41bffb => {
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x41c06d; continue; }
  pc = 0x41c002; continue;
 }
 0x41c002 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  pc = 0x41c006; continue;
 }
 0x41c006 => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if (cpu.sf != cpu.of) { pc = 0x41bfaa; continue; }
  pc = 0x41c00b; continue;
 }
 0x41c00b => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41c015 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edi); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.edx = v; }
  { let v: u8 = 0x1u8; cpu.w8(0xb4u32.wrapping_add(cpu.edx), v); }
  cpu.push(0x41c029); f_0045a670(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(1)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(4))); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xb8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xb0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edi.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x20u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41c06d => {
  { let v: u8 = 0x1u8; cpu.w8(0x8u32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x41c076); f_0045a670(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.edx); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edi.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x20u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041c0a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41c0a0); }
 let mut pc: u32 = 0x41c0a0;
 loop { match pc {
 0x41c0a0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x20u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  if cpu.zf { pc = 0x41c146; continue; }
  pc = 0x41c0b3; continue;
 }
 0x41c0b3 => {
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x41c146; continue; }
  pc = 0x41c0bf; continue;
 }
 0x41c0bf => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x41c0cf; continue; }
  pc = 0x41c0c6; continue;
 }
 0x41c0c6 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41c0cc); f_0041b920(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x41c0cf; continue;
 }
 0x41c0cf => {
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { cpu.and32(cpu.ebp, cpu.ebp); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41c105; continue; }
  pc = 0x41c0e3; continue;
 }
 0x41c0e3 => {
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  pc = 0x41c0eb; continue;
 }
 0x41c0eb => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = cpu.r8(0x10u32.wrapping_add(cpu.esp).wrapping_add(cpu.ecx.wrapping_mul(1))) as i8 as i32 as u32; cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x41c0f9); f_004c276e(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x10u32.wrapping_add(cpu.esp).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebp); }
  if (cpu.sf != cpu.of) { pc = 0x41c0eb; continue; }
  pc = 0x41c105; continue;
 }
 0x41c105 => {
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x10u32.wrapping_add(cpu.esp).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  if cpu.sf { pc = 0x41c146; continue; }
  pc = 0x41c116; continue;
 }
 0x41c116 => {
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ebx.wrapping_mul(1)); cpu.esi = v; }
  { let v: u32 = cpu.sar32(cpu.esi, 1u32); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x41c131); f_004c28b0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x41c13d; continue; }
  pc = 0x41c138; continue;
 }
 0x41c138 => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.esi); cpu.edi = v; }
  pc = 0x41c142; continue;
 }
 0x41c13d => {
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41c150; continue; }
  pc = 0x41c13f; continue;
 }
 0x41c13f => {
  { let v: u32 = 0x1u32.wrapping_add(cpu.esi); cpu.ebx = v; }
  pc = 0x41c142; continue;
 }
 0x41c142 => {
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if (cpu.sf == cpu.of) { pc = 0x41c116; continue; }
  pc = 0x41c146; continue;
 }
 0x41c146 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41c150 => {
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041c170(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41c170); }
 let mut pc: u32 = 0x41c170;
 loop { match pc {
 0x41c170 => {
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x41c176); f_004c28f5(cpu);
  { let v: u32 = cpu.and32(cpu.eax, 0x7fffu32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x0u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4d5690u32); cpu.set_st(0, v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041c190(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41c190); }
 let mut pc: u32 = 0x41c190;
 loop { match pc {
 0x41c190 => {
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x41c1b4); f_0041c240(cpu);
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { cpu.sub32(cpu.ecx, 0xffffffffu32); }
  if cpu.zf { pc = 0x41c1d0; continue; }
  pc = 0x41c1c0; continue;
 }
 0x41c1c0 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x41c1d0; continue; }
  pc = 0x41c1c9; continue;
 }
 0x41c1c9 => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x41c1d2; continue;
 }
 0x41c1d0 => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x41c1d2; continue;
 }
 0x41c1d2 => {
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x41c1df); f_0041c170(cpu);
  { let v = cpu.st(0) * cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41c21a; continue; }
  pc = 0x41c1ed; continue;
 }
 0x41c1ed => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.edi)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ebx.wrapping_mul(4)); cpu.edx = v; }
  pc = 0x41c1fb; continue;
 }
 0x41c1fb => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.st(0) + cpu.rf32(0xa0u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if !cpu.zf { pc = 0x41c223; continue; }
  pc = 0x41c210; continue;
 }
 0x41c210 => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x4u32); cpu.edx = v; }
  { cpu.sub32(cpu.ecx, cpu.esi); }
  if (cpu.sf != cpu.of) { pc = 0x41c1fb; continue; }
  pc = 0x41c218; continue;
 }
 0x41c218 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  pc = 0x41c21a; continue;
 }
 0x41c21a => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41c223 => {
  { let v: u32 = cpu.ecx.wrapping_add(cpu.ebx); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x20u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041c240(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41c240); }
 let mut pc: u32 = 0x41c240;
 loop { match pc {
 0x41c240 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x28u32); cpu.esp = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  if cpu.zf { pc = 0x41c44d; continue; }
  pc = 0x41c267; continue;
 }
 0x41c267 => {
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x41c44d; continue; }
  pc = 0x41c273; continue;
 }
 0x41c273 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x41c283; continue; }
  pc = 0x41c27a; continue;
 }
 0x41c27a => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41c280); f_0041b920(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x41c283; continue;
 }
 0x41c283 => {
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0x20u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x41c44d; continue; }
  pc = 0x41c2a1; continue;
 }
 0x41c2a1 => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { cpu.and32(cpu.ebp, cpu.ebp); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41c2c9; continue; }
  pc = 0x41c2a7; continue;
 }
 0x41c2a7 => {
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  pc = 0x41c2af; continue;
 }
 0x41c2af => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = cpu.r8(0x18u32.wrapping_add(cpu.esp).wrapping_add(cpu.ecx.wrapping_mul(1))) as i8 as i32 as u32; cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x41c2bd); f_004c276e(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x18u32.wrapping_add(cpu.esp).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebp); }
  if (cpu.sf != cpu.of) { pc = 0x41c2af; continue; }
  pc = 0x41c2c9; continue;
 }
 0x41c2c9 => {
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x18u32.wrapping_add(cpu.esp).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  if cpu.sf { pc = 0x41c44d; continue; }
  pc = 0x41c2de; continue;
 }
 0x41c2de => {
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ebx.wrapping_mul(1)); cpu.esi = v; }
  { let v: u32 = cpu.sar32(cpu.esi, 1u32); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x41c2f9); f_004c28b0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x41c305; continue; }
  pc = 0x41c300; continue;
 }
 0x41c300 => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.esi); cpu.edi = v; }
  pc = 0x41c30a; continue;
 }
 0x41c305 => {
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41c316; continue; }
  pc = 0x41c307; continue;
 }
 0x41c307 => {
  { let v: u32 = 0x1u32.wrapping_add(cpu.esi); cpu.ebx = v; }
  pc = 0x41c30a; continue;
 }
 0x41c30a => {
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if (cpu.sf == cpu.of) { pc = 0x41c2de; continue; }
  pc = 0x41c30e; continue;
 }
 0x41c30e => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x28u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41c316 => {
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if (cpu.sf != cpu.of) { pc = 0x41c44d; continue; }
  pc = 0x41c31e; continue;
 }
 0x41c31e => {
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = cpu.esi; cpu.ebp = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.edi = v; }
  if (cpu.sf != cpu.of) { pc = 0x41c3a6; continue; }
  pc = 0x41c34a; continue;
 }
 0x41c34a => {
  { let v: u32 = 0x502080u32; cpu.ebx = v; }
  pc = 0x41c34f; continue;
 }
 0x41c34f => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x41c361); f_004c28b0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x41c3a6; continue; }
  pc = 0x41c368; continue;
 }
 0x41c368 => {
  { cpu.sub32(cpu.ebx, 0x502180u32); }
  if (cpu.sf == cpu.of) { pc = 0x41c3a0; continue; }
  pc = 0x41c370; continue;
 }
 0x41c370 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(1))), 0x5fu8); }
  if cpu.zf { pc = 0x41c3a0; continue; }
  pc = 0x41c37c; continue;
 }
 0x41c37c => {
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x4u32); cpu.ebx = v; }
  { let v = cpu.st(0) + cpu.rf32(0xa0u32.wrapping_add(cpu.edx)); cpu.set_st(0, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x41c3a0; continue;
 }
 0x41c3a0 => {
  { let v: u32 = cpu.edi.wrapping_sub(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  if !cpu.sf { pc = 0x41c34f; continue; }
  pc = 0x41c3a6; continue;
 }
 0x41c3a6 => {
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edi.wrapping_mul(4)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub32(cpu.edi, cpu.ecx); }
  if (cpu.sf == cpu.of) { pc = 0x41c41f; continue; }
  pc = 0x41c3ba; continue;
 }
 0x41c3ba => {
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = 0x502080u32.wrapping_add(cpu.edx.wrapping_mul(4)); cpu.ebx = v; }
  pc = 0x41c3c5; continue;
 }
 0x41c3c5 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x41c3d7); f_004c28b0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x41c41f; continue; }
  pc = 0x41c3de; continue;
 }
 0x41c3de => {
  { cpu.sub32(cpu.ebx, 0x502180u32); }
  if (cpu.sf == cpu.of) { pc = 0x41c412; continue; }
  pc = 0x41c3e6; continue;
 }
 0x41c3e6 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebp.wrapping_mul(1))), 0x5fu8); }
  if cpu.zf { pc = 0x41c412; continue; }
  pc = 0x41c3ee; continue;
 }
 0x41c3ee => {
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x4u32); cpu.ebx = v; }
  { let v = cpu.st(0) + cpu.rf32(0xa0u32.wrapping_add(cpu.edx)); cpu.set_st(0, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x41c412; continue;
 }
 0x41c412 => {
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x24u32.wrapping_add(cpu.ecx))); }
  if (cpu.sf != cpu.of) { pc = 0x41c3c5; continue; }
  pc = 0x41c41f; continue;
 }
 0x41c41f => {
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x41c439; continue; }
  pc = 0x41c427; continue;
 }
 0x41c427 => {
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.edx), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x28u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41c439 => {
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x41c44d; continue;
 }
 0x41c44d => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x28u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041c460(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41c460); }
 let mut pc: u32 = 0x41c460;
 loop { match pc {
 0x41c460 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x41c4d9; continue; }
  pc = 0x41c469; continue;
 }
 0x41c469 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x41c479; continue; }
  pc = 0x41c470; continue;
 }
 0x41c470 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x41c476); f_0041b920(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x41c479; continue;
 }
 0x41c479 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x4e0fd8u32; cpu.push(v); }
  cpu.push(0x41c485); f_0042d2a0(cpu);
  { let v = 0x4e0fb4u32; cpu.push(v); }
  cpu.push(0x41c48f); f_0042d2a0(cpu);
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41c4c7; continue; }
  pc = 0x41c49b; continue;
 }
 0x41c49b => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edi.wrapping_mul(4))); cpu.eax = v; }
  { let v = cpu.rf32(0xa0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v: u32 = 0x20u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4e0fa4u32; cpu.push(v); }
  cpu.push(0x41c4bc); f_0042d2a0(cpu);
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x41c49b; continue; }
  pc = 0x41c4c7; continue;
 }
 0x41c4c7 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x4e0f90u32; cpu.push(v); }
  cpu.push(0x41c4d5); f_0042d2a0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x41c4d9; continue;
 }
 0x41c4d9 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041c4e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41c4e0); }
 let mut pc: u32 = 0x41c4e0;
 loop { match pc {
 0x41c4e0 => {
  { let v: u32 = cpu.r32(0x502180u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x41c4fb; continue; }
  pc = 0x41c4e9; continue;
 }
 0x41c4e9 => {
  { let v = 0x4e0fe8u32; cpu.push(v); }
  cpu.push(0x41c4f3); f_0041b450(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x502180u32, v); }
  pc = 0x41c4fb; continue;
 }
 0x41c4fb => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41c510); f_0041b7c0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041c520(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41c520); }
 let mut pc: u32 = 0x41c520;
 loop { match pc {
 0x41c520 => {
  { let v: u32 = cpu.r32(0x502180u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x41c53b; continue; }
  pc = 0x41c529; continue;
 }
 0x41c529 => {
  { let v = 0x4e0fe8u32; cpu.push(v); }
  cpu.push(0x41c533); f_0041b450(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x502180u32, v); }
  pc = 0x41c53b; continue;
 }
 0x41c53b => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41c546); f_0041c190(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041c550(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41c550); }
 let mut pc: u32 = 0x41c550;
 loop { match pc {
 0x41c550 => {
  { let v: u32 = cpu.r32(0x502180u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x41c56b; continue; }
  pc = 0x41c559; continue;
 }
 0x41c559 => {
  { let v = 0x4e0fe8u32; cpu.push(v); }
  cpu.push(0x41c563); f_0041b450(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x502180u32, v); }
  pc = 0x41c56b; continue;
 }
 0x41c56b => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41c571); f_0041c460(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041c580(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41c580); }
 let mut pc: u32 = 0x41c580;
 loop { match pc {
 0x41c580 => {
  { let v: u32 = cpu.r32(0x502180u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x41c59b; continue; }
  pc = 0x41c589; continue;
 }
 0x41c589 => {
  { let v = 0x4e0fe8u32; cpu.push(v); }
  cpu.push(0x41c593); f_0041b450(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x502180u32, v); }
  pc = 0x41c59b; continue;
 }
 0x41c59b => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41c5a1); f_0041b4e0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041c5b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41c5b0); }
 let mut pc: u32 = 0x41c5b0;
 loop { match pc {
 0x41c5b0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = 0x1451u32; cpu.ecx = v; }
  { let v: u32 = 0xb131c4u32; cpu.esi = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041c5d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41c5d0); }
 let mut pc: u32 = 0x41c5d0;
 loop { match pc {
 0x41c5d0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = 0x511u32; cpu.ecx = v; }
  { let v: u32 = 0xb11440u32; cpu.esi = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041c5f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41c5f0); }
 let mut pc: u32 = 0x41c5f0;
 loop { match pc {
 0x41c5f0 => {
  { let v: u32 = cpu.r32(0xb18884u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41c614; continue; }
  pc = 0x41c5fe; continue;
 }
 0x41c5fe => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x4e0ff0u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x41c60c); f_0042d340(cpu);
  { let v: u32 = cpu.r32(0xb18884u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x41c614; continue;
 }
 0x41c614 => {
  { let v: u32 = cpu.eax.wrapping_add(0xffffffc0u32); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x41c61f; continue; }
  pc = 0x41c61b; continue;
 }
 0x41c61b => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41c61f => {
  { let v: u32 = cpu.and32(cpu.esi, 0x3fu32); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = 0x5u32; cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0xb18384u32.wrapping_add(cpu.eax.wrapping_mul(4)); cpu.esi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041c640(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41c640); }
 let mut pc: u32 = 0x41c640;
 loop { match pc {
 0x41c640 => {
  { let v: u32 = cpu.r32(0xb18884u32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041c650(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41c650); }
 let mut pc: u32 = 0x41c650;
 loop { match pc {
 0x41c650 => {
  { let v: u32 = cpu.r32(0xb18348u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x41c674; continue; }
  pc = 0x41c65e; continue;
 }
 0x41c65e => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x4e1008u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x41c66c); f_0042d340(cpu);
  { let v: u32 = cpu.r32(0xb18348u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x41c674; continue;
 }
 0x41c674 => {
  { let v: u32 = cpu.eax.wrapping_add(0xfffff800u32); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x41c681; continue; }
  pc = 0x41c67d; continue;
 }
 0x41c67d => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41c681 => {
  { let v: u32 = cpu.and32(cpu.esi, 0x7ffu32); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(2)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = 0xba471cu32.wrapping_add(cpu.ecx.wrapping_mul(8)); cpu.esi = v; }
  { let v: u32 = 0x7au32; cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041c6b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41c6b0); }
 let mut pc: u32 = 0x41c6b0;
 loop { match pc {
 0x41c6b0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xb128d4u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xb128ccu32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041c6d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41c6d0); }
 let mut pc: u32 = 0x41c6d0;
 loop { match pc {
 0x41c6d0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp & 0xfffffff8u32; cpu.esp = v; }
  { let v: u32 = 0x1010u32; cpu.eax = v; }
  cpu.push(0x41c6e0); f_004c2920(cpu);
  { let v: u32 = cpu.r32(0xb128d4u32); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  { let v = cpu.edi; cpu.push(v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41c703; continue; }
  pc = 0x41c6ef; continue;
 }
 0x41c6ef => {
  { let v = 0x4e10fcu32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x41c6fb); f_0042d340(cpu);
  { let v: u32 = cpu.r32(0xb128d4u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x41c703; continue;
 }
 0x41c703 => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.esi); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x20u32); }
  if (cpu.sf != cpu.of) { pc = 0x41c713; continue; }
  pc = 0x41c70a; continue;
 }
 0x41c70a => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41c713 => {
  { let v: u32 = cpu.esi & 0x1fu32; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 5u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ecx); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u32 = 0xb18a1cu32.wrapping_add(cpu.eax.wrapping_mul(8)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edx)), 0x0u32); }
  if !cpu.zf { pc = 0x41c73c; continue; }
  pc = 0x41c733; continue;
 }
 0x41c733 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41c73c => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xb128c8u32); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx ^ cpu.edi; cpu.ecx = v; }
  { cpu.and8((cpu.ecx as u8), 0x4u8); }
  if cpu.zf { pc = 0x41c757; continue; }
  pc = 0x41c74e; continue;
 }
 0x41c74e => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41c757 => {
  { let v: u32 = cpu.r32(0xb18348u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x45cu32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.edi); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x800u32); }
  if (cpu.sf != cpu.of) { pc = 0x41c776; continue; }
  pc = 0x41c76d; continue;
 }
 0x41c76d => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41c776 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.edx); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x460u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1ec4cu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.ebx); cpu.edi = v; }
  { let v: u32 = 0x8u32; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { cpu.movs(4, true); }
  { let v: u32 = 0x40u32.wrapping_add(cpu.edx); cpu.esi = v; }
  { let v: u32 = 0x2cu32.wrapping_add(cpu.ebx); cpu.edi = v; }
  { let v: u32 = 0x106u32; cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.r32(0x464u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = 0x468u32.wrapping_add(cpu.edx); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1ec50u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = 0x1ec54u32.wrapping_add(cpu.ebx); cpu.edi = v; }
  { let v: u32 = 0x120u32; cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.r32(0x458u32.wrapping_add(cpu.edx)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x100u32); }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41c801; continue; }
  pc = 0x41c7de; continue;
 }
 0x41c7de => {
  { let v = 0x100u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x4e10ccu32; cpu.push(v); }
  cpu.push(0x41c7ee); f_0042d2a0(cpu);
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = 0x100u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x41c801; continue;
 }
 0x41c801 => {
  { let v: u32 = 0x400u32; cpu.ecx = v; }
  { let v: u32 = cpu.eax | 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x444u32.wrapping_add(cpu.ebx), v); }
  { cpu.stos(4, true); }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41c8b3; continue; }
  pc = 0x41c827; continue;
 }
 0x41c827 => {
  { let v: u32 = cpu.r32(0x45cu32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x7ffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0xba471cu32.wrapping_add(cpu.eax.wrapping_mul(8)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xba47bcu32.wrapping_add(cpu.eax.wrapping_mul(8))); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x3ffu32); }
  if cpu.zf { pc = 0x41c86f; continue; }
  pc = 0x41c852; continue;
 }
 0x41c852 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.edi = v; }
  { let v: u32 = 0xfffffffeu32; cpu.ecx = v; }
  { cpu.sub32(cpu.edi, cpu.ecx); }
  if !cpu.zf { pc = 0x41c867; continue; }
  pc = 0x41c85f; continue;
 }
 0x41c85f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.esp).wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  pc = 0x41c879; continue;
 }
 0x41c867 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x41c89c; continue;
 }
 0x41c86f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0xfffffffeu32; cpu.w32(0x1cu32.wrapping_add(cpu.esp).wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  pc = 0x41c879; continue;
 }
 0x41c879 => {
  { let v: u32 = cpu.r32(0x444u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0x7au32; cpu.ecx = v; }
  { let v: u32 = 0x448u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.edi = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.inc32(cpu.r32(0x444u32.wrapping_add(cpu.ebx))); cpu.w32(0x444u32.wrapping_add(cpu.ebx), v); }
  pc = 0x41c89c; continue;
 }
 0x41c89c => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { pc = 0x41c827; continue; }
  pc = 0x41c8b1; continue;
 }
 0x41c8b1 => {
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x41c8b3; continue;
 }
 0x41c8b3 => {
  { cpu.sub32(cpu.r32(0x444u32.wrapping_add(cpu.ebx)), cpu.esi); }
  if cpu.zf { pc = 0x41ca31; continue; }
  pc = 0x41c8bf; continue;
 }
 0x41c8bf => {
  { let v: u32 = 0x0u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  pc = 0x41c8c7; continue;
 }
 0x41c8c7 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = cpu.edi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41c94b; continue; }
  pc = 0x41c8d1; continue;
 }
 0x41c8d1 => {
  { let v: u32 = cpu.r32(0x45cu32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edi); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x7ffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xba471cu32.wrapping_add(cpu.eax.wrapping_mul(8))); cpu.ecx = v; }
  { let v: u32 = 0xba471cu32.wrapping_add(cpu.eax.wrapping_mul(8)); cpu.esi = v; }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x41c93c; continue; }
  pc = 0x41c901; continue;
 }
 0x41c901 => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.esp).wrapping_add(cpu.ecx.wrapping_mul(4))), 0xfffffffeu32); }
  if !cpu.zf { pc = 0x41c93c; continue; }
  pc = 0x41c908; continue;
 }
 0x41c908 => {
  { let v: u32 = 0xfffffffeu32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x444u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0x7au32; cpu.ecx = v; }
  { let v: u32 = 0x448u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.edi = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.r32(0x444u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x444u32.wrapping_add(cpu.ebx), v); }
  pc = 0x41c93c; continue;
 }
 0x41c93c => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  { let v: u32 = cpu.edi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { pc = 0x41c8d1; continue; }
  pc = 0x41c949; continue;
 }
 0x41c949 => {
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x41c94b; continue;
 }
 0x41c94b => {
  { cpu.sub32(cpu.r32(0x444u32.wrapping_add(cpu.ebx)), cpu.esi); }
  if cpu.zf { pc = 0x41ca31; continue; }
  pc = 0x41c957; continue;
 }
 0x41c957 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x8u32); }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { pc = 0x41c8c7; continue; }
  pc = 0x41c969; continue;
 }
 0x41c969 => {
  { let v = 0x4e1090u32; cpu.push(v); }
  cpu.push(0x41c973); f_0042d2a0(cpu);
  { let v: u32 = cpu.r32(0x444u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if (cpu.sf == cpu.of) { pc = 0x41ca31; continue; }
  pc = 0x41c988; continue;
 }
 0x41c988 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x41c990; continue;
 }
 0x41c990 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41ca22; continue; }
  pc = 0x41c99a; continue;
 }
 0x41c99a => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x45cu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edi); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x7ffu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xba471cu32.wrapping_add(cpu.eax.wrapping_mul(8))); cpu.ecx = v; }
  { let v: u32 = 0xba471cu32.wrapping_add(cpu.eax.wrapping_mul(8)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x41ca19; continue; }
  pc = 0x41c9ca; continue;
 }
 0x41c9ca => {
  { let v = cpu.rf32(0x68u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xb8u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x20u32); cpu.edx = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x64u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x60u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x41c9f4); f_004213a0(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x4e102cu32; cpu.push(v); }
  cpu.push(0x41ca0c); f_0042d2a0(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x28u32); cpu.esp = v; }
  { let v: u32 = 0xfffffffeu32; cpu.w32(0x1cu32.wrapping_add(cpu.esp).wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  pc = 0x41ca19; continue;
 }
 0x41ca19 => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if (cpu.sf != cpu.of) { pc = 0x41c99a; continue; }
  pc = 0x41ca22; continue;
 }
 0x41ca22 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x41c990; continue; }
  pc = 0x41ca31; continue;
 }
 0x41ca31 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041ca40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41ca40); }
 let mut pc: u32 = 0x41ca40;
 loop { match pc {
 0x41ca40 => {
  { let v: u32 = 0x514cu32; cpu.eax = v; }
  cpu.push(0x41ca4a); f_004c2920(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x41ca53); f_0042cb60(cpu);
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41ca59); f_004c2511(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { pc = 0x41ca6e; continue; }
  pc = 0x41ca66; continue;
 }
 0x41ca66 => {
  { cpu.sub32(cpu.ebx, 0x4b0u32); }
  if (cpu.sf != cpu.of) { pc = 0x41ca7d; continue; }
  pc = 0x41ca6e; continue;
 }
 0x41ca6e => {
  { let v = 0x4e1150u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x41ca7a); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x41ca7d; continue;
 }
 0x41ca7d => {
  { let v = 0x2u32; cpu.push(v); }
  cpu.push(0x41ca84); f_0042cb60(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0xb131c4u32.wrapping_add(cpu.ebx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax.wrapping_add(0xb14484u32); cpu.eax = v; }
  pc = 0x41ca99; continue;
 }
 0x41ca99 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), cpu.r8(0x0u32.wrapping_add(cpu.esi))); }
  if !cpu.zf { pc = 0x41cabd; continue; }
  pc = 0x41caa1; continue;
 }
 0x41caa1 => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x41cab9; continue; }
  pc = 0x41caa5; continue;
 }
 0x41caa5 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), cpu.r8(0x1u32.wrapping_add(cpu.esi))); }
  if !cpu.zf { pc = 0x41cabd; continue; }
  pc = 0x41caaf; continue;
 }
 0x41caaf => {
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x41ca99; continue; }
  pc = 0x41cab9; continue;
 }
 0x41cab9 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x41cac2; continue;
 }
 0x41cabd => {
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x41cac2; continue;
 }
 0x41cac2 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x41cb91; continue; }
  pc = 0x41caca; continue;
 }
 0x41caca => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x1451u32; cpu.ecx = v; }
  { let v: u32 = 0xb131c4u32; cpu.esi = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.movs(4, true); }
  { let v: u32 = 0x1451u32; cpu.ecx = v; }
  { let v: u32 = 0xb131c4u32; cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { cpu.stos(4, true); }
  { let v: u32 = cpu.edx; cpu.w32(0xb18304u32, v); }
  pc = 0x41caf7; continue;
 }
 0x41caf7 => {
  { cpu.sub32(cpu.ebp, cpu.ebx); }
  if !cpu.zf { pc = 0x41cb01; continue; }
  pc = 0x41cafb; continue;
 }
 0x41cafb => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  pc = 0x41cb0c; continue;
 }
 0x41cb01 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp).wrapping_add(cpu.ebp.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = 0x12d8u32.wrapping_add(cpu.esp).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.esi = v; }
  pc = 0x41cb0c; continue;
 }
 0x41cb0c => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.esi)), 0x0u8); }
  if cpu.zf { pc = 0x41cb78; continue; }
  pc = 0x41cb11; continue;
 }
 0x41cb11 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.edx).wrapping_add(cpu.ebx.wrapping_mul(1)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x3e80u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41cb40; continue; }
  pc = 0x41cb2b; continue;
 }
 0x41cb2b => {
  { let v = 0x4e1130u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x41cb37); f_0042d340(cpu);
  { let v: u32 = cpu.r32(0xb18304u32); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x41cb40; continue;
 }
 0x41cb40 => {
  { let v: u32 = cpu.edx; cpu.w32(0xb131c4u32.wrapping_add(cpu.ebp.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xb18304u32); cpu.edx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = 0xb14484u32.wrapping_add(cpu.edx); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0xb18304u32); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ebx.wrapping_mul(1)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xb18304u32, v); }
  pc = 0x41cb78; continue;
 }
 0x41cb78 => {
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { cpu.sub32(cpu.ebp, 0x4b0u32); }
  if (cpu.sf != cpu.of) { pc = 0x41caf7; continue; }
  pc = 0x41cb85; continue;
 }
 0x41cb85 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.sub32(cpu.ebx, 0x1u32); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  if !cpu.zf { pc = 0x41cb91; continue; }
  pc = 0x41cb8c; continue;
 }
 0x41cb8c => {
  cpu.push(0x41cb91); f_00423aa0(cpu);
  pc = 0x41cb91; continue;
 }
 0x41cb91 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x514cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041cba0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41cba0); }
 let mut pc: u32 = 0x41cba0;
 loop { match pc {
 0x41cba0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = 0x4e11f4u32; cpu.esi = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x41cbae; continue;
 }
 0x41cbae => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x41cbd6; continue; }
  pc = 0x41cbb8; continue;
 }
 0x41cbb8 => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x41cbd2; continue; }
  pc = 0x41cbbc; continue;
 }
 0x41cbbc => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x41cbd6; continue; }
  pc = 0x41cbc8; continue;
 }
 0x41cbc8 => {
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x41cbae; continue; }
  pc = 0x41cbd2; continue;
 }
 0x41cbd2 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x41cbdb; continue;
 }
 0x41cbd6 => {
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x41cbdb; continue;
 }
 0x41cbdb => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x41cbf7; continue; }
  pc = 0x41cbdf; continue;
 }
 0x41cbdf => {
  { let v = 0x4e11dcu32; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  cpu.push(0x41cbeb); f_0042d340(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41cbf7 => {
  { let v: u32 = 0x4e11d8u32; cpu.esi = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x41cbfe; continue;
 }
 0x41cbfe => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x41cc26; continue; }
  pc = 0x41cc08; continue;
 }
 0x41cc08 => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x41cc22; continue; }
  pc = 0x41cc0c; continue;
 }
 0x41cc0c => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x41cc26; continue; }
  pc = 0x41cc18; continue;
 }
 0x41cc18 => {
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x41cbfe; continue; }
  pc = 0x41cc22; continue;
 }
 0x41cc22 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x41cc2b; continue;
 }
 0x41cc26 => {
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x41cc2b; continue;
 }
 0x41cc2b => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x41cc4a; continue; }
  pc = 0x41cc2f; continue;
 }
 0x41cc2f => {
  cpu.push(0x41cc34); f_0041ca40(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41cc3e); f_0042cc30(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41cc4a => {
  { let v: u32 = 0x4e11ccu32; cpu.esi = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x41cc51; continue;
 }
 0x41cc51 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x41cc79; continue; }
  pc = 0x41cc5b; continue;
 }
 0x41cc5b => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x41cc75; continue; }
  pc = 0x41cc5f; continue;
 }
 0x41cc5f => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x41cc79; continue; }
  pc = 0x41cc6b; continue;
 }
 0x41cc6b => {
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x41cc51; continue; }
  pc = 0x41cc75; continue;
 }
 0x41cc75 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x41cc7e; continue;
 }
 0x41cc79 => {
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x41cc7e; continue;
 }
 0x41cc7e => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x41cca4; continue; }
  pc = 0x41cc82; continue;
 }
 0x41cc82 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x41cc89); f_0042cb60(cpu);
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41cc8f); f_004c25ec(cpu);
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  cpu.push(0x41cc9b); f_0045e910(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41cca4 => {
  { let v: u32 = 0x4e11c0u32; cpu.esi = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x41ccab; continue;
 }
 0x41ccab => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x41ccd3; continue; }
  pc = 0x41ccb5; continue;
 }
 0x41ccb5 => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x41cccf; continue; }
  pc = 0x41ccb9; continue;
 }
 0x41ccb9 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x41ccd3; continue; }
  pc = 0x41ccc5; continue;
 }
 0x41ccc5 => {
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x41ccab; continue; }
  pc = 0x41cccf; continue;
 }
 0x41cccf => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x41ccd8; continue;
 }
 0x41ccd3 => {
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x41ccd8; continue;
 }
 0x41ccd8 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x41cce7; continue; }
  pc = 0x41ccdc; continue;
 }
 0x41ccdc => {
  cpu.push(0x41cce1); f_0040a9c0(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41cce7 => {
  { let v: u32 = 0x4e11b8u32; cpu.esi = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x41ccee; continue;
 }
 0x41ccee => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x41cd16; continue; }
  pc = 0x41ccf8; continue;
 }
 0x41ccf8 => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x41cd12; continue; }
  pc = 0x41ccfc; continue;
 }
 0x41ccfc => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x41cd16; continue; }
  pc = 0x41cd08; continue;
 }
 0x41cd08 => {
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x41ccee; continue; }
  pc = 0x41cd12; continue;
 }
 0x41cd12 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x41cd1b; continue;
 }
 0x41cd16 => {
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x41cd1b; continue;
 }
 0x41cd1b => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x41cd34; continue; }
  pc = 0x41cd1f; continue;
 }
 0x41cd1f => {
  { let v: u32 = 0x140u32; cpu.ecx = v; }
  { let v: u32 = 0xb18384u32; cpu.edi = v; }
  { cpu.stos(4, true); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41cd34 => {
  { let v: u32 = 0x4e11a8u32; cpu.esi = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x41cd3b; continue;
 }
 0x41cd3b => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x41cd63; continue; }
  pc = 0x41cd45; continue;
 }
 0x41cd45 => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x41cd5f; continue; }
  pc = 0x41cd49; continue;
 }
 0x41cd49 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x41cd63; continue; }
  pc = 0x41cd55; continue;
 }
 0x41cd55 => {
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x41cd3b; continue; }
  pc = 0x41cd5f; continue;
 }
 0x41cd5f => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x41cd68; continue;
 }
 0x41cd63 => {
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x41cd68; continue;
 }
 0x41cd68 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x41cd8b; continue; }
  pc = 0x41cd6c; continue;
 }
 0x41cd6c => {
  { let v: u32 = cpu.r32(0xad6660u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x41cd7e; continue; }
  pc = 0x41cd78; continue;
 }
 0x41cd78 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41cd7e => {
  { let v = 0x4e1174u32; cpu.push(v); }
  cpu.push(0x41cd88); f_0042c460(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x41cd8b; continue;
 }
 0x41cd8b => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041cda0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41cda0); }
 let mut pc: u32 = 0x41cda0;
 loop { match pc {
 0x41cda0 => {
  { let v: u32 = cpu.r32(0xae9fb4u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0xffffffc0u32.wrapping_add(cpu.ecx); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x41cdc3; continue; }
  pc = 0x41cdb1; continue;
 }
 0x41cdb1 => {
  { let v = 0x4e1250u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x41cdbd); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41cdc3 => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41cdd9; continue; }
  pc = 0x41cdc7; continue;
 }
 0x41cdc7 => {
  { let v = 0x4e1218u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x41cdd3); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41cdd9 => {
  { let v: u32 = cpu.r32(0xad6558u32); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.esi & 0x3fu32; cpu.esi = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 10u32); cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0xae9fb8u32); cpu.esi = v; }
  { cpu.sub32(cpu.edx, 0x2u32); }
  if !cpu.zf { pc = 0x41ce05; continue; }
  pc = 0x41cdf6; continue;
 }
 0x41cdf6 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4e1200u32; cpu.push(v); }
  cpu.push(0x41ce02); f_0042d2a0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x41ce05; continue;
 }
 0x41ce05 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x41ce0b); f_0042cc30(cpu);
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x41ce12); f_0042cb60(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x41ce19); f_0041cba0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041ce20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41ce20); }
 let mut pc: u32 = 0x41ce20;
 loop { match pc {
 0x41ce20 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x41ce31); f_00426270(cpu);
  cpu.push(0x41ce36); f_00426a70(cpu);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0xc98760u32); cpu.push(0x41ce3d); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041ce50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41ce50); }
 let mut pc: u32 = 0x41ce50;
 loop { match pc {
 0x41ce50 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = 0x5u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41ce5c); f_00438eb0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041ce60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41ce60); }
 let mut pc: u32 = 0x41ce60;
 loop { match pc {
 0x41ce60 => {
  { let v: u32 = cpu.r32(0x502184u32); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0xb061f4u32, v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x41ce76; continue; }
  pc = 0x41ce73; continue;
 }
 0x41ce73 => {
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x41ce76); cpu.call(t);
  pc = 0x41ce76; continue;
 }
 0x41ce76 => {
  cpu.push(0x41ce7b); f_00458810(cpu);
  { let v = 0x5u32; cpu.push(v); }
  { let v: u32 = 0x0u32; cpu.w32(0x502184u32, v); }
  cpu.push(0x41ce8c); f_00438e60(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041ce90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41ce90); }
 let mut pc: u32 = 0x41ce90;
 loop { match pc {
 0x41ce90 => {
  cpu.push(0x41ce95); f_00458840(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  if !cpu.zf { pc = 0x41cead; continue; }
  pc = 0x41ce9f; continue;
 }
 0x41ce9f => {
  { let v = 0x4e1288u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41ceaa); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x41cead; continue;
 }
 0x41cead => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x7cu32; cpu.ecx = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { cpu.stos(4, true); }
  { let v: u32 = 0x42d110u32; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x42d2a0u32; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x42d2f0u32; cpu.w32(0xcu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x41ce50u32; cpu.w32(0x10u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x4392b0u32; cpu.w32(0x14u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x42d340u32; cpu.w32(0x18u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x42e010u32; cpu.w32(0x1cu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x42ee00u32; cpu.w32(0x20u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x42f2a0u32; cpu.w32(0x24u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x42cb50u32; cpu.w32(0x28u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x42cb60u32; cpu.w32(0x2cu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x42cb80u32; cpu.w32(0x30u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x4452c0u32; cpu.w32(0x34u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x430df0u32; cpu.w32(0x38u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x431090u32; cpu.w32(0x3cu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x431140u32; cpu.w32(0x40u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x4311c0u32; cpu.w32(0x44u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x42c460u32; cpu.w32(0x48u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x41ffa0u32; cpu.w32(0x50u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x423490u32; cpu.w32(0x4cu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x41ce20u32; cpu.w32(0x54u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x426750u32; cpu.w32(0x58u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x426780u32; cpu.w32(0x5cu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x42a810u32; cpu.w32(0x60u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x42a9b0u32; cpu.w32(0x64u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x42bb40u32; cpu.w32(0x68u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x42bfc0u32; cpu.w32(0x6cu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x426920u32; cpu.w32(0x70u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x426a90u32; cpu.w32(0x74u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x43ed20u32; cpu.w32(0x78u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x43ed80u32; cpu.w32(0x7cu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x43eec0u32; cpu.w32(0x80u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x43ee10u32; cpu.w32(0x88u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x43edf0u32; cpu.w32(0x84u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x43ee70u32; cpu.w32(0x8cu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x43ea60u32; cpu.w32(0x90u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x43ea80u32; cpu.w32(0x94u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x43ec30u32; cpu.w32(0x98u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x43ec90u32; cpu.w32(0x9cu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x43eef0u32; cpu.w32(0xa0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x43ed10u32; cpu.w32(0xa4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x4414c0u32; cpu.w32(0xa8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x441570u32; cpu.w32(0xacu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x441690u32; cpu.w32(0xb0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x432f90u32; cpu.w32(0xb4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x433000u32; cpu.w32(0xb8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x41ff70u32; cpu.w32(0xbcu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xc98768u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xc8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xc9877cu32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xccu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xc98764u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xd0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xc98748u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xd4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xc9874cu32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xd8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xc98750u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xdcu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xc98754u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xe0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xc9876cu32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xe4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xc98770u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xe8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xc98778u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xecu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xc98774u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xf0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xc98788u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xf4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xc98790u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xf8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xc987c4u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x100u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xc987c8u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x104u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xc98780u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfcu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x40cee0u32; cpu.w32(0xc0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xc9875cu32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xc4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xc987f4u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x108u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xc987a0u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10cu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xc98800u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x11cu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xc98804u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x120u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xc987a4u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x124u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xc987e4u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x110u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xc987e8u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x114u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xc987ecu32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x118u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x41c5b0u32; cpu.w32(0x128u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x41c6d0u32; cpu.w32(0x12cu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x41c6b0u32; cpu.w32(0x130u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x41c5d0u32; cpu.w32(0x134u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x41c650u32; cpu.w32(0x138u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x41c640u32; cpu.w32(0x13cu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x41c5f0u32; cpu.w32(0x140u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x41cda0u32; cpu.w32(0x144u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x41c4e0u32; cpu.w32(0x148u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x41c520u32; cpu.w32(0x14cu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x41c550u32; cpu.w32(0x150u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x41c580u32; cpu.w32(0x154u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xc987ccu32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x158u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x44db00u32; cpu.w32(0x15cu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x44db20u32; cpu.w32(0x164u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x44db40u32; cpu.w32(0x168u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x44dc60u32; cpu.w32(0x16cu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x44dd60u32; cpu.w32(0x170u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xc987d0u32); cpu.eax = v; }
  { let v: u32 = 0x44ddf0u32; cpu.w32(0x17cu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x174u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x44de40u32; cpu.w32(0x180u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x44dea0u32; cpu.w32(0x184u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x44dfd0u32; cpu.w32(0x188u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x44e030u32; cpu.w32(0x18cu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x44e090u32; cpu.w32(0x190u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x44e2c0u32; cpu.w32(0x194u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x44e3b0u32; cpu.w32(0x198u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x44e360u32; cpu.w32(0x19cu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x44e550u32; cpu.w32(0x1a0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x44e6a0u32; cpu.w32(0x1a4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x44e7d0u32; cpu.w32(0x1a8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x44e950u32; cpu.w32(0x1acu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x44e880u32; cpu.w32(0x1b0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x44eaa0u32; cpu.w32(0x1b4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x44eb00u32; cpu.w32(0x1b8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x44eb60u32; cpu.w32(0x1bcu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x44ebb0u32; cpu.w32(0x1c0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x44ec00u32; cpu.w32(0x1c4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x44ece0u32; cpu.w32(0x1c8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x44fe40u32; cpu.w32(0x1ccu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x450560u32; cpu.w32(0x1d4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x451c90u32; cpu.w32(0x1d8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x44d920u32; cpu.w32(0x1dcu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x44d9e0u32; cpu.w32(0x1e0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x44d980u32; cpu.w32(0x1e4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x44d9b0u32; cpu.w32(0x1e8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x44da10u32; cpu.w32(0x1ecu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x44daf0u32; cpu.w32(0x178u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x1u32; cpu.w32(0xb061f4u32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041d350(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41d350); }
 let mut pc: u32 = 0x41d350;
 loop { match pc {
 0x41d350 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x1f4u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x41d35c); f_0045a670(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0xb131c4u32); cpu.eax = v; }
  { let v = 0x4df9ccu32; cpu.push(v); }
  { let v: u32 = 0xb14484u32.wrapping_add(cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41d374); f_0043dfa0(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4e12c4u32; cpu.push(v); }
  { let v = 0x40u32; cpu.push(v); }
  { let v = 0xb18308u32; cpu.push(v); }
  cpu.push(0x41d386); f_0043de20(cpu);
  cpu.push(0x41d38b); f_0043ea60(cpu);
  cpu.push(0x41d390); f_0041ce60(cpu);
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = 0x502184u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x41d39f); f_0041ce90(cpu);
  { let v: u32 = cpu.r32(0xae9fb4u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xae9fb0u32); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x502184u32); cpu.edx = v; }
  { let v: u32 = 0x2cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x6u32; cpu.w32(0xb06160u32, v); }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.push(0x41d3c3); cpu.call(t);
  { let v: u32 = 0x7u32; cpu.w32(0xb06160u32, v); }
  cpu.push(0x41d3d2); f_0045a670(cpu);
  { let v: u32 = cpu.eax.wrapping_sub(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x24u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0xcu32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf64(0x4d5680u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0x4e12a4u32; cpu.push(v); }
  cpu.push(0x41d3f2); f_0042d110(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x1f4u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041d400(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41d400); }
 let mut pc: u32 = 0x41d400;
 loop { match pc {
 0x41d400 => {
  { let v: u32 = cpu.r32(0x502184u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x41d40a; continue; }
  pc = 0x41d409; continue;
 }
 0x41d409 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41d40a => {
  pc = cpu.r32(0xcu32.wrapping_add(cpu.eax)); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041d410(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41d410); }
 let mut pc: u32 = 0x41d410;
 loop { match pc {
 0x41d410 => {
  { let v: u32 = cpu.r32(0xafa108u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xb131acu32); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x502184u32); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.push(0x41d42a); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041d430(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41d430); }
 let mut pc: u32 = 0x41d430;
 loop { match pc {
 0x41d430 => {
  { let v: u32 = cpu.r32(0xafa108u32); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0xb131c0u32, v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x41d514; continue; }
  pc = 0x41d447; continue;
 }
 0x41d447 => {
  { let v: u32 = cpu.r32(0xb128ccu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xb06208u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xb131b8u32); cpu.edx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v: u32 = cpu.eax ^ cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1f4u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41d49a; continue; }
  pc = 0x41d46d; continue;
 }
 0x41d46d => {
  { let v: u32 = cpu.r32(0xc9ca0cu32); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xb131b8u32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xb131b0u32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xb131acu32, v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x41d4f3; continue; }
  pc = 0x41d48b; continue;
 }
 0x41d48b => {
  { let v = 0x4e12dcu32; cpu.push(v); }
  cpu.push(0x41d495); f_0042d110(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x41d4f3; continue;
 }
 0x41d49a => {
  { cpu.sub32(cpu.eax, 0x64u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41d4cb; continue; }
  pc = 0x41d49f; continue;
 }
 0x41d49f => {
  { let v: u32 = cpu.r32(0xc9ca0cu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x41d4b9; continue; }
  pc = 0x41d4ac; continue;
 }
 0x41d4ac => {
  { let v = 0x4e12d4u32; cpu.push(v); }
  cpu.push(0x41d4b6); f_0042d110(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x41d4b9; continue;
 }
 0x41d4b9 => {
  { let v: u32 = cpu.r32(0xb131b8u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 1u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xb131b8u32, v); }
  pc = 0x41d4f3; continue;
 }
 0x41d4cb => {
  { let v: u32 = cpu.r32(0xb131bcu32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x41d4e8; continue; }
  pc = 0x41d4d4; continue;
 }
 0x41d4d4 => {
  { let v: u32 = cpu.r32(0xb131b8u32); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0xb131bcu32, v); }
  { let v: u32 = cpu.eax.wrapping_sub(0x2u32); cpu.eax = v; }
  pc = 0x41d4ee; continue;
 }
 0x41d4e8 => {
  { let v: u32 = cpu.r32(0xb131b8u32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x41d4ee; continue;
 }
 0x41d4ee => {
  { let v: u32 = cpu.eax; cpu.w32(0xb131b8u32, v); }
  pc = 0x41d4f3; continue;
 }
 0x41d4f3 => {
  { let v: u32 = cpu.r32(0xc9ca0cu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x41d514; continue; }
  pc = 0x41d500; continue;
 }
 0x41d500 => {
  { let v: u32 = cpu.r32(0xb131b8u32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x4e12d0u32; cpu.push(v); }
  cpu.push(0x41d511); f_0042d110(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x41d514; continue;
 }
 0x41d514 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041d520(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41d520); }
 let mut pc: u32 = 0x41d520;
 loop { match pc {
 0x41d520 => {
  { cpu.and8(cpu.r8(0xb128c8u32), 0x2u8); }
  if !cpu.zf { pc = 0x41d587; continue; }
  pc = 0x41d529; continue;
 }
 0x41d529 => {
  { let v: u32 = 0x8u32; cpu.w32(0xb06160u32, v); }
  cpu.push(0x41d538); f_0040d4f0(cpu);
  { let v: u32 = cpu.r32(0xb128ccu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xb06208u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xb131b0u32, v); }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.edx); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xb1289cu32); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xb131b8u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xafa120u32, v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); }
  if cpu.zf { pc = 0x41d57d; continue; }
  pc = 0x41d565; continue;
 }
 0x41d565 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41d56b); f_0042c460(cpu);
  { let v = 0x500a98u32; cpu.push(v); }
  { let v = 0x4e12e8u32; cpu.push(v); }
  cpu.push(0x41d57a); f_0042f2a0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x41d57d; continue;
 }
 0x41d57d => {
  cpu.push(0x41d582); f_004392c0(cpu);
  f_0040ad60(cpu); return;
 }
 0x41d587 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041d590(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41d590); }
 let mut pc: u32 = 0x41d590;
 loop { match pc {
 0x41d590 => {
  { let v: u32 = cpu.r32(0xb06160u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x8u32); }
  if cpu.zf { pc = 0x41d5ea; continue; }
  pc = 0x41d59a; continue;
 }
 0x41d59a => {
  { cpu.sub32(cpu.eax, 0x7u32); }
  if !cpu.zf { pc = 0x41d75a; continue; }
  pc = 0x41d5a3; continue;
 }
 0x41d5a3 => {
  { let v: u32 = cpu.r32(0xafa108u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x41d5c5; continue; }
  pc = 0x41d5ac; continue;
 }
 0x41d5ac => {
  { let v: u32 = cpu.r32(0xafa110u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x41d5c0; continue; }
  pc = 0x41d5b5; continue;
 }
 0x41d5b5 => {
  { let v: u32 = 0x1u32; cpu.w32(0xafa110u32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41d5c0 => {
  cpu.push(0x41d5c5); f_004204e0(cpu);
  pc = 0x41d5c5; continue;
 }
 0x41d5c5 => {
  { let v: u32 = cpu.r32(0xb131c0u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x41d5dd; continue; }
  pc = 0x41d5ce; continue;
 }
 0x41d5ce => {
  { let v: u32 = 0x0u32; cpu.w32(0xb131c0u32, v); }
  cpu.push(0x41d5dd); f_0041d520(cpu);
  pc = 0x41d5dd; continue;
 }
 0x41d5dd => {
  { cpu.sub32(cpu.r32(0xb06160u32), 0x8u32); }
  if !cpu.zf { pc = 0x41d75a; continue; }
  pc = 0x41d5ea; continue;
 }
 0x41d5ea => {
  { let v: u32 = cpu.r32(0xb128c4u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x41d602; continue; }
  pc = 0x41d5f3; continue;
 }
 0x41d5f3 => {
  { let v = 0x4e1324u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x41d5ff); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x41d602; continue;
 }
 0x41d602 => {
  { let v: u32 = cpu.r32(0xad6c80u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x41d61f; continue; }
  pc = 0x41d60e; continue;
 }
 0x41d60e => {
  { let v: u32 = cpu.r32(0xad6660u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x41d75a; continue; }
  pc = 0x41d61f; continue;
 }
 0x41d61f => {
  { let v: u32 = cpu.r32(0xb128c8u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x502188u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx ^ cpu.ecx; cpu.edx = v; }
  { cpu.and8((cpu.edx as u8), 0x4u8); }
  if cpu.zf { pc = 0x41d639; continue; }
  pc = 0x41d632; continue;
 }
 0x41d632 => {
  cpu.push(0x41d637); f_00423450(cpu);
  pc = 0x41d657; continue;
 }
 0x41d639 => {
  { let v: u32 = cpu.r32(0xb128ccu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xb131b4u32); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (cpu.sf == cpu.of) { pc = 0x41d657; continue; }
  pc = 0x41d648; continue;
 }
 0x41d648 => {
  { let v = 0x4e12f8u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x41d654); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x41d657; continue;
 }
 0x41d657 => {
  { let v: u32 = cpu.r32(0xafa108u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xb128c8u32); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xb128ccu32); cpu.ebx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.ecx; cpu.w32(0x502188u32, v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xb131b4u32, v); }
  if cpu.zf { pc = 0x41d686; continue; }
  pc = 0x41d679; continue;
 }
 0x41d679 => {
  { let v: u32 = cpu.r32(0xc9872cu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x41d6d3; continue; }
  pc = 0x41d686; continue;
 }
 0x41d686 => {
  { let v: u32 = cpu.r32(0xc9ca04u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xb131b8u32); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edx)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xb06208u32); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xb131b0u32); cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  { let v: u32 = cpu.eax; cpu.w32(0xb131acu32, v); }
  if (cpu.sf == cpu.of) { pc = 0x41d6b8; continue; }
  pc = 0x41d6b1; continue;
 }
 0x41d6b1 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xb131acu32, v); }
  pc = 0x41d6b8; continue;
 }
 0x41d6b8 => {
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edx); cpu.ecx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0xfffffffbu32); cpu.ebx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  { let v: u32 = cpu.eax; cpu.w32(0xb131b0u32, v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  if (cpu.sf != cpu.of) { pc = 0x41d6d8; continue; }
  pc = 0x41d6c7; continue;
 }
 0x41d6c7 => {
  { let v: u32 = 0x1u32; cpu.w32(0xb131bcu32, v); }
  pc = 0x41d6d8; continue;
 }
 0x41d6d3 => {
  { let v: u32 = cpu.r32(0xb131acu32); cpu.eax = v; }
  pc = 0x41d6d8; continue;
 }
 0x41d6d8 => {
  { let v: u32 = cpu.r32(0xb131c0u32); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x41d6ed; continue; }
  pc = 0x41d6e3; continue;
 }
 0x41d6e3 => {
  cpu.push(0x41d6e8); f_0041d430(cpu);
  { let v: u32 = cpu.r32(0xb131acu32); cpu.eax = v; }
  pc = 0x41d6ed; continue;
 }
 0x41d6ed => {
  { let v: u32 = cpu.r32(0xafa108u32); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x41d75a; continue; }
  pc = 0x41d6f7; continue;
 }
 0x41d6f7 => {
  { let v: u32 = cpu.r32(0xb128bcu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x41d735; continue; }
  pc = 0x41d704; continue;
 }
 0x41d704 => {
  { let v: u32 = cpu.r32(0xafa11cu32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x41d717; continue; }
  pc = 0x41d70d; continue;
 }
 0x41d70d => {
  cpu.push(0x41d712); f_0045a670(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xafa11cu32, v); }
  pc = 0x41d717; continue;
 }
 0x41d717 => {
  { let v: u32 = cpu.r32(0xafa118u32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xafa118u32, v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xafa120u32); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(2)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xb131acu32, v); }
  pc = 0x41d735; continue;
 }
 0x41d735 => {
  { cpu.sub32(cpu.eax, cpu.r32(0xb128ccu32)); }
  if (cpu.sf != cpu.of) { pc = 0x41d75a; continue; }
  pc = 0x41d73d; continue;
 }
 0x41d73d => {
  cpu.push(0x41d742); f_004204e0(cpu);
  { cpu.sub32(cpu.r32(0xb06160u32), 0x8u32); }
  if !cpu.zf { pc = 0x41d75a; continue; }
  pc = 0x41d74b; continue;
 }
 0x41d74b => {
  { let v: u32 = cpu.r32(0xb131acu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xb128ccu32); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x41d73d; continue; }
  pc = 0x41d75a; continue;
 }
 0x41d75a => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041d760(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41d760); }
 let mut pc: u32 = 0x41d760;
 loop { match pc {
 0x41d760 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  cpu.push(0x41d768); f_0042cb50(cpu);
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41d779; continue; }
  pc = 0x41d76d; continue;
 }
 0x41d76d => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x41d774); f_0042cb60(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x41d779; continue;
 }
 0x41d779 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x41d77f); f_004346d0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041d790(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41d790); }
 let mut pc: u32 = 0x41d790;
 loop { match pc {
 0x41d790 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  cpu.push(0x41d798); f_0042cb50(cpu);
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41d7a9; continue; }
  pc = 0x41d79d; continue;
 }
 0x41d79d => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x41d7a4); f_0042cb60(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x41d7a9; continue;
 }
 0x41d7a9 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x41d7b1); f_00435300(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041d7c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41d7c0); }
 let mut pc: u32 = 0x41d7c0;
 loop { match pc {
 0x41d7c0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  cpu.push(0x41d7c8); f_0042cb50(cpu);
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41d7d9; continue; }
  pc = 0x41d7cd; continue;
 }
 0x41d7cd => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x41d7d4); f_0042cb60(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x41d7d9; continue;
 }
 0x41d7d9 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x41d7e1); f_00435300(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041d7f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41d7f0); }
 let mut pc: u32 = 0x41d7f0;
 loop { match pc {
 0x41d7f0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  cpu.push(0x41d7f8); f_0042cb50(cpu);
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41d809; continue; }
  pc = 0x41d7fd; continue;
 }
 0x41d7fd => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x41d804); f_0042cb60(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x41d809; continue;
 }
 0x41d809 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x41d80f); f_00434d80(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041d820(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41d820); }
 let mut pc: u32 = 0x41d820;
 loop { match pc {
 0x41d820 => {
  pc = 0x4245b0; continue;
 }
 0x4245b0 => {
  { let v: u32 = cpu.r32(0x504248u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.zf { pc = 0x4245d9; continue; }
  pc = 0x4245bd; continue;
 }
 0x4245bd => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df79cu32; cpu.push(v); }
  cpu.push(0x4245ca); f_0042d2a0(cpu);
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x504248u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if !cpu.zf { pc = 0x4245bd; continue; }
  pc = 0x4245d9; continue;
 }
 0x4245d9 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041d830(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41d830); }
 let mut pc: u32 = 0x41d830;
 loop { match pc {
 0x41d830 => {
  cpu.push(0x41d835); f_0042cb50(cpu);
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41d84b; continue; }
  pc = 0x41d83a; continue;
 }
 0x41d83a => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x41d841); f_0042cb60(cpu);
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41d847); f_004245e0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41d84b => {
  { let v = 0x4e1344u32; cpu.push(v); }
  cpu.push(0x41d855); f_0042d110(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041d860(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41d860); }
 let mut pc: u32 = 0x41d860;
 loop { match pc {
 0x41d860 => {
  cpu.push(0x41d865); f_0042cb50(cpu);
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41d880; continue; }
  pc = 0x41d86a; continue;
 }
 0x41d86a => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x41d873); f_0042cb60(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41d87c); f_004249a0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41d880 => {
  { let v = 0x4e1368u32; cpu.push(v); }
  cpu.push(0x41d88a); f_0042d110(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041d890(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41d890); }
 let mut pc: u32 = 0x41d890;
 loop { match pc {
 0x41d890 => {
  cpu.push(0x41d895); f_0042cb50(cpu);
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41d8b0; continue; }
  pc = 0x41d89a; continue;
 }
 0x41d89a => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x41d8a3); f_0042cb60(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41d8ac); f_004249a0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41d8b0 => {
  { let v = 0x4e1390u32; cpu.push(v); }
  cpu.push(0x41d8ba); f_0042d110(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041d8c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41d8c0); }
 let mut pc: u32 = 0x41d8c0;
 loop { match pc {
 0x41d8c0 => {
  pc = 0x4250c0; continue;
 }
 0x4250c0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = 0x4d1e7fu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x1010u32; cpu.eax = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  cpu.push(0x4250df); f_004c2920(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x4250f6); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x1030u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x425116); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = 0x49a0c0u32; cpu.push(v); }
  { let v = 0x4add40u32; cpu.push(v); }
  { let v = 0x400u32; cpu.push(v); }
  { let v: u32 = 0x2cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u8 = 0x1u8; cpu.w8(0x103cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x425141); f_004c2140(cpu);
  { let v: u32 = 0x4e3a50u32; cpu.edx = v; }
  { let v: u8 = 0x2u8; cpu.w8(0x1028u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x425172; continue; }
  pc = 0x425152; continue;
 }
 0x425152 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x42515e); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.edx), v); }
  pc = 0x42527d; continue;
 }
 0x425172 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if !cpu.zf { pc = 0x4251cb; continue; }
  pc = 0x42517a; continue;
 }
 0x42517a => {
  { let v: u32 = 0x4e3a50u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x425199); f_00441d00(cpu);
  { let v: u32 = 0x4e3a50u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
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
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x42527d; continue;
 }
 0x4251cb => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x4e3a50u32); }
  if cpu.zf { pc = 0x42527d; continue; }
  pc = 0x4251d7; continue;
 }
 0x4251d7 => {
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x4251e0); f_00441c70(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x4e3a50u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x425231; continue; }
  pc = 0x4251ed; continue;
 }
 0x4251ed => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0x4e3a50u32); }
  if cpu.cf { pc = 0x425231; continue; }
  pc = 0x4251fa; continue;
 }
 0x4251fa => {
  { let v: u8 = cpu.r8(0x4e3a50u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = 0x4e3a50u32; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x425222; continue; }
  pc = 0x42520d; continue;
 }
 0x42520d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x4e3a50u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x42520d; continue; }
  pc = 0x425222; continue;
 }
 0x425222 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)).wrapping_sub(cpu.edx); cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x42527d; continue;
 }
 0x425231 => {
  { let v: u32 = 0x4e3a50u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x425250); f_00441d00(cpu);
  { let v: u32 = 0x4e3a50u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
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
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x42527d; continue;
 }
 0x42527d => {
  { let v: u32 = 0x4e3a40u32; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x4252a7; continue; }
  pc = 0x425286; continue;
 }
 0x425286 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x425292); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x425361; continue;
 }
 0x4252a7 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x425315; continue; }
  pc = 0x4252af; continue;
 }
 0x4252af => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x4e3a40u32); }
  if cpu.zf { pc = 0x425361; continue; }
  pc = 0x4252bb; continue;
 }
 0x4252bb => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x4252c4); f_00441c70(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x4e3a40u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x425315; continue; }
  pc = 0x4252d1; continue;
 }
 0x4252d1 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x4e3a40u32); }
  if cpu.cf { pc = 0x425315; continue; }
  pc = 0x4252de; continue;
 }
 0x4252de => {
  { let v: u8 = cpu.r8(0x4e3a40u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = 0x4e3a40u32; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x425306; continue; }
  pc = 0x4252f1; continue;
 }
 0x4252f1 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x4e3a40u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x4252f1; continue; }
  pc = 0x425306; continue;
 }
 0x425306 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)).wrapping_sub(cpu.edx); cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x425361; continue;
 }
 0x425315 => {
  { let v: u32 = 0x4e3a40u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x425334); f_00441d00(cpu);
  { let v: u32 = 0x4e3a40u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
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
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x425361; continue;
 }
 0x425361 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = 0x4e38d0u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x425372); f_004c2bea(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if !cpu.zf { pc = 0x4253d3; continue; }
  pc = 0x42537b; continue;
 }
 0x42537b => {
  { let v = 0x49a0c0u32; cpu.push(v); }
  { let v = 0x400u32; cpu.push(v); }
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u8 = 0x1u8; cpu.w8(0x1038u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x425399); f_004c21c2(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x1028u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x4253b2; continue; }
  pc = 0x4253a9; continue;
 }
 0x4253a9 => {
  cpu.push(0x4253ae); f_004053c0(cpu);
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x4253b2; continue;
 }
 0x4253b2 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x1028u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x4255f3; continue; }
  pc = 0x4253c9; continue;
 }
 0x4253c9 => {
  cpu.push(0x4253ce); f_004053c0(cpu);
  pc = 0x4255f3; continue;
 }
 0x4253d3 => {
  { let v = 0x4e3a38u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4253de); f_00424640(cpu);
  { let v = 0x4e3a30u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4253e9); f_00424640(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4e3a14u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4253fb); f_00424640(cpu);
  { let v = 0x4e3a08u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x425406); f_00424640(cpu);
  { let v = 0x4e3a00u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x425411); f_00424640(cpu);
  { let v = 0x4e39f8u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x42541c); f_00424640(cpu);
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4e39d8u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x42542e); f_00424640(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x40u32); cpu.esp = v; }
  { let v = 0x4e39d0u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x42543c); f_00424640(cpu);
  { let v: u32 = cpu.r32(0x504248u32); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x50420cu32, v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x504208u32, v); }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x42548b; continue; }
  pc = 0x42545d; continue;
 }
 0x42545d => {
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.ebp = v; }
  pc = 0x425461; continue;
 }
 0x425461 => {
  { cpu.sub32(cpu.edx, 0x400u32); }
  if (cpu.sf == cpu.of) { pc = 0x425480; continue; }
  pc = 0x425469; continue;
 }
 0x425469 => {
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.ebp.wrapping_add(0x4u32); cpu.ebp = v; }
  cpu.push(0x42547b); f_00406d20(cpu);
  { let v: u32 = cpu.r32(0x504248u32); cpu.eax = v; }
  pc = 0x425480; continue;
 }
 0x425480 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.edi)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if !cpu.zf { pc = 0x425461; continue; }
  pc = 0x42548b; continue;
 }
 0x42548b => {
  { cpu.sub32(cpu.edx, cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x425503; continue; }
  pc = 0x42548f; continue;
 }
 0x42548f => {
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  pc = 0x425497; continue;
 }
 0x425495 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x425497; continue;
 }
 0x425497 => {
  { let v: u32 = cpu.edi | 0xffffffffu32; cpu.edi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  pc = 0x42549c; continue;
 }
 0x42549c => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp).wrapping_add(cpu.ebx.wrapping_mul(1))); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4254ca; continue; }
  pc = 0x4254a4; continue;
 }
 0x4254a4 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.eax)), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4254ca; continue; }
  pc = 0x4254aa; continue;
 }
 0x4254aa => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.sf != cpu.of) { pc = 0x4254c8; continue; }
  pc = 0x4254ae; continue;
 }
 0x4254ae => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp).wrapping_add(cpu.edi.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp).wrapping_add(cpu.ebx.wrapping_mul(1))); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x4254c1); f_00441910(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x4254ca; continue; }
  pc = 0x4254c8; continue;
 }
 0x4254c8 => {
  { let v: u32 = cpu.ebp; cpu.edi = v; }
  pc = 0x4254ca; continue;
 }
 0x4254ca => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x4u32); cpu.ebx = v; }
  { cpu.sub32(cpu.ebp, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x42549c; continue; }
  pc = 0x4254d6; continue;
 }
 0x4254d6 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp).wrapping_add(cpu.edi.wrapping_mul(4))); cpu.edx = v; }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp).wrapping_add(cpu.edi.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4254e7); f_00424f70(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = 0x500a98u32; cpu.push(v); }
  cpu.push(0x4254f6); f_00406d20(cpu);
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x425495; continue; }
  pc = 0x425501; continue;
 }
 0x425501 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x425503; continue;
 }
 0x425503 => {
  { let v = 0x4e39c8u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x42550e); f_00424640(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x504208u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x50420cu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x4e39a4u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x42552f); f_00424640(cpu);
  { let v = 0x4e399cu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x42553a); f_00424640(cpu);
  { let v = 0x4e3990u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x425545); f_00424640(cpu);
  { let v = 0x4e3984u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x425550); f_00424640(cpu);
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4e3964u32; cpu.push(v); }
  cpu.push(0x425561); f_0042d2a0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x40u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x42556a); f_004c2b3c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x1028u32.wrapping_add(cpu.esp), v); }
  { let v = 0x49a0c0u32; cpu.push(v); }
  { let v = 0x400u32; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x42558b); f_004c21c2(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x1028u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x4255c4; continue; }
  pc = 0x42559b; continue;
 }
 0x42559b => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x4255c0; continue; }
  pc = 0x4255ac; continue;
 }
 0x4255ac => {
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x4255c0; continue; }
  pc = 0x4255b0; continue;
 }
 0x4255b0 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x4255b7); f_004053b0(cpu);
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4255bd); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x4255c0; continue;
 }
 0x4255c0 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x4255c4; continue;
 }
 0x4255c4 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x1028u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x4255f3; continue; }
  pc = 0x4255d7; continue;
 }
 0x4255d7 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.ebx); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x4255f3; continue; }
  pc = 0x4255e8; continue;
 }
 0x4255e8 => {
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x4255f3; continue; }
  pc = 0x4255ec; continue;
 }
 0x4255ec => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x4255f3); f_00405520(cpu);
  pc = 0x4255f3; continue;
 }
 0x4255f3 => {
  { let v: u32 = cpu.r32(0x1020u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x101cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041d8d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41d8d0); }
 let mut pc: u32 = 0x41d8d0;
 loop { match pc {
 0x41d8d0 => {
  { let v = 0x41d760u32; cpu.push(v); }
  { let v = 0x4e1448u32; cpu.push(v); }
  cpu.push(0x41d8df); f_0042cd30(cpu);
  { let v = 0x41d790u32; cpu.push(v); }
  { let v = 0x4e1438u32; cpu.push(v); }
  cpu.push(0x41d8ee); f_0042cd30(cpu);
  { let v = 0x41d7c0u32; cpu.push(v); }
  { let v = 0x4e1428u32; cpu.push(v); }
  cpu.push(0x41d8fd); f_0042cd30(cpu);
  { let v = 0x41d7f0u32; cpu.push(v); }
  { let v = 0x4e1414u32; cpu.push(v); }
  cpu.push(0x41d90c); f_0042cd30(cpu);
  { let v = 0x41d820u32; cpu.push(v); }
  { let v = 0x4e1404u32; cpu.push(v); }
  cpu.push(0x41d91b); f_0042cd30(cpu);
  { let v = 0x41d830u32; cpu.push(v); }
  { let v = 0x4e13f4u32; cpu.push(v); }
  cpu.push(0x41d92a); f_0042cd30(cpu);
  { let v = 0x41d860u32; cpu.push(v); }
  { let v = 0x4e13e4u32; cpu.push(v); }
  cpu.push(0x41d939); f_0042cd30(cpu);
  { let v = 0x41d890u32; cpu.push(v); }
  { let v = 0x4e13d0u32; cpu.push(v); }
  cpu.push(0x41d948); f_0042cd30(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x40u32); cpu.esp = v; }
  { let v = 0x41d8c0u32; cpu.push(v); }
  { let v = 0x4e13bcu32; cpu.push(v); }
  cpu.push(0x41d95a); f_0042cd30(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041d960(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41d960); }
 let mut pc: u32 = 0x41d960;
 loop { match pc {
 0x41d960 => {
  { let v: u32 = cpu.r32(0xc9f2d8u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x41d995; continue; }
  pc = 0x41d969; continue;
 }
 0x41d969 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0xb2u32; cpu.edi = v; }
  { let v: u32 = 0xc9d678u32; cpu.esi = v; }
  pc = 0x41d975; continue;
 }
 0x41d975 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), 0x0u32); }
  if cpu.zf { pc = 0x41d987; continue; }
  pc = 0x41d97a; continue;
 }
 0x41d97a => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x41d984); f_0041f9c0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x41d987; continue;
 }
 0x41d987 => {
  { let v: u32 = cpu.esi.wrapping_add(0xcu32); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.esi, 0xc9d6a8u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41d975; continue; }
  pc = 0x41d993; continue;
 }
 0x41d993 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x41d995; continue;
 }
 0x41d995 => {
  { let v: u32 = cpu.r32(0xc9f2d8u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u8 = (cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax; cpu.w32(0xc9f2d8u32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041d9b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41d9b0); }
 let mut pc: u32 = 0x41d9b0;
 loop { match pc {
 0x41d9b0 => {
  { let v: u32 = cpu.r32(0xc9f2d8u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x41d9f0; continue; }
  pc = 0x41d9b9; continue;
 }
 0x41d9b9 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0xb2u32; cpu.edi = v; }
  { let v: u32 = 0xc9d678u32; cpu.esi = v; }
  pc = 0x41d9c5; continue;
 }
 0x41d9c5 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), 0x0u32); }
  if cpu.zf { pc = 0x41d9d7; continue; }
  pc = 0x41d9ca; continue;
 }
 0x41d9ca => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x41d9d4); f_0041f9c0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x41d9d7; continue;
 }
 0x41d9d7 => {
  { let v: u32 = cpu.esi.wrapping_add(0xcu32); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.esi, 0xc9d6a8u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41d9c5; continue; }
  pc = 0x41d9e3; continue;
 }
 0x41d9e3 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.w32(0xc9f2d8u32, v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41d9f0 => {
  { let v: u32 = 0x1u32; cpu.w32(0xc9f2d8u32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041da00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41da00); }
 let mut pc: u32 = 0x41da00;
 loop { match pc {
 0x41da00 => {
  { let v: u32 = 0x0u32; cpu.w32(0xc9f2d8u32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041da10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41da10); }
 let mut pc: u32 = 0x41da10;
 loop { match pc {
 0x41da10 => {
  { let v: u32 = 0x1u32; cpu.w32(0xc9f3b8u32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041da20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41da20); }
 let mut pc: u32 = 0x41da20;
 loop { match pc {
 0x41da20 => {
  { let v: u32 = cpu.r32(0xad9e54u32); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0xc9f3b8u32, v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x41da3b; continue; }
  pc = 0x41da36; continue;
 }
 0x41da36 => {
  pc = 0x41de70; continue;
 }
 0x41da3b => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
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
pub fn f_0041da40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41da40); }
 let mut pc: u32 = 0x41da40;
 loop { match pc {
 0x41da40 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x41da47); f_0042cb60(cpu);
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x41da5b; continue; }
  pc = 0x41da50; continue;
 }
 0x41da50 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41da56); f_004c2511(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x41da5e; continue;
 }
 0x41da5b => {
  { let v: u32 = cpu.eax | 0xffffffffu32; cpu.eax = v; }
  pc = 0x41da5e; continue;
 }
 0x41da5e => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if cpu.zf { pc = 0x41dab6; continue; }
  pc = 0x41da69; continue;
 }
 0x41da69 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.zf { pc = 0x41dab6; continue; }
  pc = 0x41da70; continue;
 }
 0x41da70 => {
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x41da78; continue; }
  pc = 0x41da74; continue;
 }
 0x41da74 => {
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x41da7f; continue;
 }
 0x41da78 => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x41daa9; continue; }
  pc = 0x41da7c; continue;
 }
 0x41da7c => {
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  pc = 0x41da7f; continue;
 }
 0x41da7f => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x41dab6; continue; }
  pc = 0x41da86; continue;
 }
 0x41da86 => {
  { let v = 0x2u32; cpu.push(v); }
  cpu.push(0x41da8d); f_0042cb60(cpu);
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41da93); f_004c2511(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x1u32; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x1u32; cpu.w32(0x14u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41daa9 => {
  { let v = 0x4e1458u32; cpu.push(v); }
  cpu.push(0x41dab3); f_0042d110(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x41dab6; continue;
 }
 0x41dab6 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041dac0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41dac0); }
 let mut pc: u32 = 0x41dac0;
 loop { match pc {
 0x41dac0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x41dac9); f_0042cb60(cpu);
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub8((cpu.ecx as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x41db39; continue; }
  pc = 0x41dad4; continue;
 }
 0x41dad4 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41dada); f_004c2511(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), cpu.eax); }
  if !cpu.zf { pc = 0x41dae9; continue; }
  pc = 0x41dae5; continue;
 }
 0x41dae5 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x41daf1; continue;
 }
 0x41dae9 => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.esi)), cpu.eax); }
  if !cpu.zf { pc = 0x41db45; continue; }
  pc = 0x41daee; continue;
 }
 0x41daee => {
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  pc = 0x41daf1; continue;
 }
 0x41daf1 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), cpu.ebx); }
  if !cpu.zf { pc = 0x41db45; continue; }
  pc = 0x41daf5; continue;
 }
 0x41daf5 => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.esi)), cpu.ebx); }
  if !cpu.zf { pc = 0x41db45; continue; }
  pc = 0x41dafa; continue;
 }
 0x41dafa => {
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x41db04); f_0042cb60(cpu);
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41db0a); f_004c2511(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x41db24; continue; }
  pc = 0x41db11; continue;
 }
 0x41db11 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41db24 => {
  { let v: u32 = cpu.r32(0xc9f2b8u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41db39 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.eax), v); }
  pc = 0x41db45; continue;
 }
 0x41db45 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041db50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41db50); }
 let mut pc: u32 = 0x41db50;
 loop { match pc {
 0x41db50 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x41db98; continue; }
  pc = 0x41db6c; continue;
 }
 0x41db6c => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x41db7f; continue; }
  pc = 0x41db73; continue;
 }
 0x41db73 => {
  { let v: u32 = cpu.r32(0xad6c88u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  pc = 0x41db95; continue;
 }
 0x41db7f => {
  { let v: u32 = cpu.r32(0xad6c88u32); cpu.edx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  pc = 0x41db95; continue;
 }
 0x41db95 => {
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  pc = 0x41db98; continue;
 }
 0x41db98 => {
  { let v = (cpu.r32(0xcu32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0xc9f2b8u32); cpu.edx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) / (cpu.r32(0x0u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x4d5338u32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x41dbcb; continue; }
  pc = 0x41dbbf; continue;
 }
 0x41dbbf => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf32(0x4d5338u32); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41dbcb => {
  { let a = cpu.st(0); let b = cpu.rf32(0x4d53e8u32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x41dbe0; continue; }
  pc = 0x41dbd8; continue;
 }
 0x41dbd8 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf32(0x4d53e8u32); cpu.fpush(v); }
  pc = 0x41dbe0; continue;
 }
 0x41dbe0 => {
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041dbf0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41dbf0); }
 let mut pc: u32 = 0x41dbf0;
 loop { match pc {
 0x41dbf0 => {
  { let v = 0xc9f280u32; cpu.push(v); }
  cpu.push(0x41dbfa); f_0041da40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041dc00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41dc00); }
 let mut pc: u32 = 0x41dc00;
 loop { match pc {
 0x41dc00 => {
  { let v = 0xc9f280u32; cpu.push(v); }
  cpu.push(0x41dc0a); f_0041dac0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041dc10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41dc10); }
 let mut pc: u32 = 0x41dc10;
 loop { match pc {
 0x41dc10 => {
  { let v = 0xc9f2a0u32; cpu.push(v); }
  cpu.push(0x41dc1a); f_0041da40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041dc20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41dc20); }
 let mut pc: u32 = 0x41dc20;
 loop { match pc {
 0x41dc20 => {
  { let v = 0xc9f2a0u32; cpu.push(v); }
  cpu.push(0x41dc2a); f_0041dac0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041dc30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41dc30); }
 let mut pc: u32 = 0x41dc30;
 loop { match pc {
 0x41dc30 => {
  { let v = 0xc9f2e0u32; cpu.push(v); }
  cpu.push(0x41dc3a); f_0041da40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041dc40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41dc40); }
 let mut pc: u32 = 0x41dc40;
 loop { match pc {
 0x41dc40 => {
  { let v = 0xc9f2e0u32; cpu.push(v); }
  cpu.push(0x41dc4a); f_0041dac0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041dc50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41dc50); }
 let mut pc: u32 = 0x41dc50;
 loop { match pc {
 0x41dc50 => {
  { let v = 0xc9f300u32; cpu.push(v); }
  cpu.push(0x41dc5a); f_0041da40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041dc60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41dc60); }
 let mut pc: u32 = 0x41dc60;
 loop { match pc {
 0x41dc60 => {
  { let v = 0xc9f300u32; cpu.push(v); }
  cpu.push(0x41dc6a); f_0041dac0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041dc70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41dc70); }
 let mut pc: u32 = 0x41dc70;
 loop { match pc {
 0x41dc70 => {
  { let v = 0xc9f2c0u32; cpu.push(v); }
  cpu.push(0x41dc7a); f_0041da40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041dc80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41dc80); }
 let mut pc: u32 = 0x41dc80;
 loop { match pc {
 0x41dc80 => {
  { let v = 0xc9f2c0u32; cpu.push(v); }
  cpu.push(0x41dc8a); f_0041dac0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041dc90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41dc90); }
 let mut pc: u32 = 0x41dc90;
 loop { match pc {
 0x41dc90 => {
  { let v = 0xc9f3a0u32; cpu.push(v); }
  cpu.push(0x41dc9a); f_0041da40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041dca0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41dca0); }
 let mut pc: u32 = 0x41dca0;
 loop { match pc {
 0x41dca0 => {
  { let v = 0xc9f3a0u32; cpu.push(v); }
  cpu.push(0x41dcaa); f_0041dac0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041dcb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41dcb0); }
 let mut pc: u32 = 0x41dcb0;
 loop { match pc {
 0x41dcb0 => {
  { let v = 0xc9f340u32; cpu.push(v); }
  cpu.push(0x41dcba); f_0041da40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041dcc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41dcc0); }
 let mut pc: u32 = 0x41dcc0;
 loop { match pc {
 0x41dcc0 => {
  { let v = 0xc9f340u32; cpu.push(v); }
  cpu.push(0x41dcca); f_0041dac0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041dcd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41dcd0); }
 let mut pc: u32 = 0x41dcd0;
 loop { match pc {
 0x41dcd0 => {
  { let v = 0xc9f240u32; cpu.push(v); }
  cpu.push(0x41dcda); f_0041da40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041dce0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41dce0); }
 let mut pc: u32 = 0x41dce0;
 loop { match pc {
 0x41dce0 => {
  { let v = 0xc9f240u32; cpu.push(v); }
  cpu.push(0x41dcea); f_0041dac0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041dcf0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41dcf0); }
 let mut pc: u32 = 0x41dcf0;
 loop { match pc {
 0x41dcf0 => {
  { let v = 0xc9f320u32; cpu.push(v); }
  cpu.push(0x41dcfa); f_0041da40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041dd00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41dd00); }
 let mut pc: u32 = 0x41dd00;
 loop { match pc {
 0x41dd00 => {
  { let v = 0xc9f320u32; cpu.push(v); }
  cpu.push(0x41dd0a); f_0041dac0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041dd10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41dd10); }
 let mut pc: u32 = 0x41dd10;
 loop { match pc {
 0x41dd10 => {
  { let v = 0xc9f380u32; cpu.push(v); }
  cpu.push(0x41dd1a); f_0041da40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041dd20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41dd20); }
 let mut pc: u32 = 0x41dd20;
 loop { match pc {
 0x41dd20 => {
  { let v = 0xc9f380u32; cpu.push(v); }
  cpu.push(0x41dd2a); f_0041dac0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041dd30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41dd30); }
 let mut pc: u32 = 0x41dd30;
 loop { match pc {
 0x41dd30 => {
  { let v = 0xc9f3d8u32; cpu.push(v); }
  cpu.push(0x41dd3a); f_0041dac0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041dd40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41dd40); }
 let mut pc: u32 = 0x41dd40;
 loop { match pc {
 0x41dd40 => {
  { let v = 0xc9f260u32; cpu.push(v); }
  cpu.push(0x41dd4a); f_0041da40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041dd50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41dd50); }
 let mut pc: u32 = 0x41dd50;
 loop { match pc {
 0x41dd50 => {
  { let v = 0xc9f260u32; cpu.push(v); }
  cpu.push(0x41dd5a); f_0041dac0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041dd60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41dd60); }
 let mut pc: u32 = 0x41dd60;
 loop { match pc {
 0x41dd60 => {
  { let v = 0xc9f360u32; cpu.push(v); }
  cpu.push(0x41dd6a); f_0041da40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041dd70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41dd70); }
 let mut pc: u32 = 0x41dd70;
 loop { match pc {
 0x41dd70 => {
  { let v = 0xc9f360u32; cpu.push(v); }
  cpu.push(0x41dd7a); f_0041dac0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041dd80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41dd80); }
 let mut pc: u32 = 0x41dd80;
 loop { match pc {
 0x41dd80 => {
  { let v = 0xc9f480u32; cpu.push(v); }
  cpu.push(0x41dd8a); f_0041da40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041dd90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41dd90); }
 let mut pc: u32 = 0x41dd90;
 loop { match pc {
 0x41dd90 => {
  { let v = 0xc9f480u32; cpu.push(v); }
  cpu.push(0x41dd9a); f_0041dac0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041dda0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41dda0); }
 let mut pc: u32 = 0x41dda0;
 loop { match pc {
 0x41dda0 => {
  { let v = 0xc9f3c0u32; cpu.push(v); }
  cpu.push(0x41ddaa); f_0041da40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041ddb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41ddb0); }
 let mut pc: u32 = 0x41ddb0;
 loop { match pc {
 0x41ddb0 => {
  { let v = 0xc9f3c0u32; cpu.push(v); }
  cpu.push(0x41ddba); f_0041dac0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041ddc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41ddc0); }
 let mut pc: u32 = 0x41ddc0;
 loop { match pc {
 0x41ddc0 => {
  { let v = 0xc9f3d8u32; cpu.push(v); }
  cpu.push(0x41ddca); f_0041da40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041ddd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41ddd0); }
 let mut pc: u32 = 0x41ddd0;
 loop { match pc {
 0x41ddd0 => {
  { let v = 0xc9f3f0u32; cpu.push(v); }
  cpu.push(0x41ddda); f_0041da40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041dde0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41dde0); }
 let mut pc: u32 = 0x41dde0;
 loop { match pc {
 0x41dde0 => {
  { let v = 0xc9f3f0u32; cpu.push(v); }
  cpu.push(0x41ddea); f_0041dac0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041ddf0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41ddf0); }
 let mut pc: u32 = 0x41ddf0;
 loop { match pc {
 0x41ddf0 => {
  { let v = 0xc9f408u32; cpu.push(v); }
  cpu.push(0x41ddfa); f_0041da40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041de00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41de00); }
 let mut pc: u32 = 0x41de00;
 loop { match pc {
 0x41de00 => {
  { let v = 0xc9f408u32; cpu.push(v); }
  cpu.push(0x41de0a); f_0041dac0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041de10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41de10); }
 let mut pc: u32 = 0x41de10;
 loop { match pc {
 0x41de10 => {
  { let v = 0xc9f420u32; cpu.push(v); }
  cpu.push(0x41de1a); f_0041da40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041de20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41de20); }
 let mut pc: u32 = 0x41de20;
 loop { match pc {
 0x41de20 => {
  { let v = 0xc9f420u32; cpu.push(v); }
  cpu.push(0x41de2a); f_0041dac0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041de30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41de30); }
 let mut pc: u32 = 0x41de30;
 loop { match pc {
 0x41de30 => {
  { let v = 0xc9f438u32; cpu.push(v); }
  cpu.push(0x41de3a); f_0041da40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041de40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41de40); }
 let mut pc: u32 = 0x41de40;
 loop { match pc {
 0x41de40 => {
  { let v = 0xc9f438u32; cpu.push(v); }
  cpu.push(0x41de4a); f_0041dac0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041de50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41de50); }
 let mut pc: u32 = 0x41de50;
 loop { match pc {
 0x41de50 => {
  { let v = 0xc9f450u32; cpu.push(v); }
  cpu.push(0x41de5a); f_0041da40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041de60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41de60); }
 let mut pc: u32 = 0x41de60;
 loop { match pc {
 0x41de60 => {
  { let v = 0xc9f450u32; cpu.push(v); }
  cpu.push(0x41de6a); f_0041dac0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041de90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41de90); }
 let mut pc: u32 = 0x41de90;
 loop { match pc {
 0x41de90 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xc9f270u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x41deaa; continue; }
  pc = 0x41de9a; continue;
 }
 0x41de9a => {
  { let v: u32 = cpu.r32(0xc9f49cu32); cpu.eax = v; }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) * (cpu.r32(0xb06204u32) as i32 as f64); cpu.set_st(0, v); }
  pc = 0x41deb0; continue;
 }
 0x41deaa => {
  { let v = (cpu.r32(0xb06204u32) as i32 as f64); cpu.fpush(v); }
  pc = 0x41deb0; continue;
 }
 0x41deb0 => {
  { let v = cpu.st(0) * cpu.rf64(0x4d5680u32); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0xc9f370u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  if !cpu.zf { pc = 0x41df0c; continue; }
  pc = 0x41dec3; continue;
 }
 0x41dec3 => {
  { let v = 0xc9f300u32; cpu.push(v); }
  cpu.push(0x41decd); f_0041db50(cpu);
  { let v: u32 = cpu.r32(0xc9f2bcu32); cpu.ecx = v; }
  { let v = 0xc9f2e0u32; cpu.push(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1cu32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x8u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0xb18a0cu32) - cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0xb18a0cu32, v); cpu.fpop(); }
  cpu.push(0x41def0); f_0041db50(cpu);
  { let v: u32 = cpu.r32(0xc9f2bcu32); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0) * cpu.rf32(0x1cu32.wrapping_add(cpu.edx)); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x0u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0xb18a0cu32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0xb18a0cu32, v); cpu.fpop(); }
  pc = 0x41df0c; continue;
 }
 0x41df0c => {
  { let v = 0xc9f340u32; cpu.push(v); }
  cpu.push(0x41df16); f_0041db50(cpu);
  { let v: u32 = cpu.r32(0xc9f498u32); cpu.eax = v; }
  { let v = 0xc9f240u32; cpu.push(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1cu32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x8u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0xb18a08u32) - cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0xb18a08u32, v); cpu.fpop(); }
  cpu.push(0x41df38); f_0041db50(cpu);
  { let v: u32 = cpu.r32(0xc9f498u32); cpu.ecx = v; }
  { let v = cpu.st(0) * cpu.rf32(0x1cu32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x8u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0xb18a08u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0xb18a08u32, v); cpu.fpop(); }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041df60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41df60); }
 let mut pc: u32 = 0x41df60;
 loop { match pc {
 0x41df60 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xc9f370u32); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x41dfb3; continue; }
  pc = 0x41df72; continue;
 }
 0x41df72 => {
  { let v = 0xc9f300u32; cpu.push(v); }
  cpu.push(0x41df7c); f_0041db50(cpu);
  { let v = cpu.st(0) * cpu.rf32(0x4d56a0u32); cpu.set_st(0, v); }
  cpu.push(0x41df87); f_004c22b8(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v = 0xc9f2e0u32; cpu.push(v); }
  { let v = (cpu.r32(0x8u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x41df9d); f_0041db50(cpu);
  { let v = cpu.st(0) * cpu.rf32(0x4d56a0u32); cpu.set_st(0, v); }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.esp)) - cpu.st(0); cpu.set_st(0, v); }
  cpu.push(0x41dfaf); f_004c22b8(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  pc = 0x41dfb3; continue;
 }
 0x41dfb3 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0xc9f380u32; cpu.push(v); }
  cpu.push(0x41dfc0); f_0041db50(cpu);
  { let v = cpu.st(0) * cpu.rf32(0x4d56a0u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) + (cpu.r32(0x10u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.set_st(0, v); }
  cpu.push(0x41dfcf); f_004c22b8(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v = 0xc9f320u32; cpu.push(v); }
  { let v = (cpu.r32(0x14u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x41dfe5); f_0041db50(cpu);
  { let v = cpu.st(0) * cpu.rf32(0x4d56a0u32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)) - cpu.st(0); cpu.set_st(0, v); }
  cpu.push(0x41dff4); f_004c22b8(cpu);
  { let v = 0xc9f280u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  cpu.push(0x41e000); f_0041db50(cpu);
  { let v = cpu.st(0) * cpu.rf32(0x4d56a0u32); cpu.set_st(0, v); }
  cpu.push(0x41e00b); f_004c22b8(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v = 0xc9f2a0u32; cpu.push(v); }
  { let v = (cpu.r32(0x1cu32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf32(0x1cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x41e021); f_0041db50(cpu);
  { let v = cpu.st(0) * cpu.rf32(0x4d56a0u32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)) - cpu.st(0); cpu.set_st(0, v); }
  cpu.push(0x41e030); f_004c22b8(cpu);
  { let v = 0xc9f2c0u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  cpu.push(0x41e03c); f_0041db50(cpu);
  { let v = cpu.st(0) * cpu.rf32(0x4d56a0u32); cpu.set_st(0, v); }
  cpu.push(0x41e047); f_004c22b8(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v = 0xc9f3a0u32; cpu.push(v); }
  { let v = (cpu.r32(0x24u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf32(0x24u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x41e05d); f_0041db50(cpu);
  { let v = cpu.st(0) * cpu.rf32(0x4d56a0u32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)) - cpu.st(0); cpu.set_st(0, v); }
  cpu.push(0x41e06c); f_004c22b8(cpu);
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41e072); f_0043bbd0(cpu);
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xeu32.wrapping_add(cpu.esi), v); }
  cpu.push(0x41e07f); f_0043bbd0(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xfu32.wrapping_add(cpu.esi), v); }
  cpu.push(0x41e088); f_0043bbd0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x24u32); cpu.esp = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x10u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041e0a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41e0a0); }
 let mut pc: u32 = 0x41e0a0;
 loop { match pc {
 0x41e0a0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x41e0b0; continue; }
  pc = 0x41e0a8; continue;
 }
 0x41e0a8 => {
  { let v: u32 = cpu.r32(0xb18360u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x41e0b0; continue;
 }
 0x41e0b0 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x41e0c0; continue; }
  pc = 0x41e0b8; continue;
 }
 0x41e0b8 => {
  { let v: u32 = cpu.r32(0xb18364u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x41e0c0; continue;
 }
 0x41e0c0 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x41e0dc; continue; }
  pc = 0x41e0c8; continue;
 }
 0x41e0c8 => {
  { let v: u32 = cpu.r32(0xc9f2d8u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xb18368u32); cpu.edx = v; }
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.sbb32(cpu.ecx, cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, cpu.edx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x41e0dc; continue;
 }
 0x41e0dc => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041e0e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41e0e0); }
 let mut pc: u32 = 0x41e0e0;
 loop { match pc {
 0x41e0e0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xb18360u32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xb18364u32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn o_0041e100(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41e100); }
 let mut pc: u32 = 0x41e100;
 loop { match pc {
 0x41e100 => {
  { let v: u32 = cpu.r32(0xc9f2d8u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x41e133; continue; }
  pc = 0x41e109; continue;
 }
 0x41e109 => {
  { let v: u32 = cpu.r32(0xb1835cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xb1834cu32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xb1834cu32.wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xb1835cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.r32(0xb18354u32.wrapping_add(cpu.eax.wrapping_mul(4))), cpu.edx); cpu.w32(0xb18354u32.wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41e133 => {
  { let v: u32 = cpu.r32(0xb18360u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xb18364u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xb18360u32, v); }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edx); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.ecx; cpu.w32(0xb18364u32, v); }
  if (cpu.sf == cpu.of) { pc = 0x41e160; continue; }
  pc = 0x41e159; continue;
 }
 0x41e159 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xb18360u32, v); }
  pc = 0x41e160; continue;
 }
 0x41e160 => {
  { let v: u32 = cpu.r32(0xb12868u32); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41e170; continue; }
  pc = 0x41e16a; continue;
 }
 0x41e16a => {
  { let v: u32 = cpu.edx; cpu.w32(0xb18360u32, v); }
  pc = 0x41e170; continue;
 }
 0x41e170 => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if (cpu.sf == cpu.of) { pc = 0x41e17c; continue; }
  pc = 0x41e174; continue;
 }
 0x41e174 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xb18364u32, v); }
  pc = 0x41e17c; continue;
 }
 0x41e17c => {
  { let v: u32 = cpu.r32(0xb1286cu32); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41e18a; continue; }
  pc = 0x41e185; continue;
 }
 0x41e185 => {
  { let v: u32 = cpu.eax; cpu.w32(0xb18364u32, v); }
  pc = 0x41e18a; continue;
 }
 0x41e18a => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041e190(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41e190); }
 let mut pc: u32 = 0x41e190;
 loop { match pc {
 0x41e190 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.sf != cpu.of) { pc = 0x41e19e; continue; }
  pc = 0x41e199; continue;
 }
 0x41e199 => {
  { cpu.sub32(cpu.esi, 0x6u32); }
  if (cpu.sf != cpu.of) { pc = 0x41e1bb; continue; }
  pc = 0x41e19e; continue;
 }
 0x41e19e => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x4e1478u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x41e1ab); f_0042d340(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xb1836cu32.wrapping_add(cpu.esi.wrapping_mul(4)), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41e1bb => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xb1836cu32.wrapping_add(cpu.esi.wrapping_mul(4)), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041e1d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41e1d0); }
 let mut pc: u32 = 0x41e1d0;
 loop { match pc {
 0x41e1d0 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xc9f270u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x41e1ea; continue; }
  pc = 0x41e1da; continue;
 }
 0x41e1da => {
  { let v: u32 = cpu.r32(0xc9f49cu32); cpu.eax = v; }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) * (cpu.r32(0xb06204u32) as i32 as f64); cpu.set_st(0, v); }
  pc = 0x41e1f0; continue;
 }
 0x41e1ea => {
  { let v = (cpu.r32(0xb06204u32) as i32 as f64); cpu.fpush(v); }
  pc = 0x41e1f0; continue;
 }
 0x41e1f0 => {
  { let v = cpu.st(0) * cpu.rf64(0x4d5680u32); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0xc9f2bcu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xc9871cu32); cpu.edx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0xb18a0cu32); cpu.fpush(v); }
  { let v = (cpu.r32(0xb18374u32) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1cu32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x4u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf64(0x4d56b0u32); cpu.set_st(0, v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0xb18a0cu32, v); cpu.fpop(); }
  { let v = (cpu.r32(0xb1836cu32) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1cu32.wrapping_add(cpu.edx)); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x4d56a8u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf64(0x4d56b0u32); cpu.set_st(0, v); }
  cpu.push(0x41e246); f_004c22b8(cpu);
  { let v: u32 = cpu.r8(0xfu32.wrapping_add(cpu.esi)) as i8 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.eax); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x41e252); f_0043bbd0(cpu);
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xfu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xc9f498u32); cpu.edx = v; }
  { let v = cpu.rf32(0xb18a08u32); cpu.fpush(v); }
  { let v = (cpu.r32(0xb18378u32) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0xc9881cu32); cpu.eax = v; }
  { let v = cpu.st(0) * cpu.rf32(0x1cu32.wrapping_add(cpu.edx)); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x8u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf64(0x4d56b0u32); cpu.set_st(0, v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0xb18a08u32, v); cpu.fpop(); }
  { let v = (cpu.r32(0xb18370u32) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1cu32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x4d56a4u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf64(0x4d56b0u32); cpu.set_st(0, v); }
  cpu.push(0x41e29b); f_004c22b8(cpu);
  { let v: u32 = cpu.r8(0xeu32.wrapping_add(cpu.esi)) as i8 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.eax); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x41e2a7); f_0043bbd0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xeu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041e2b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41e2b0); }
 let mut pc: u32 = 0x41e2b0;
 loop { match pc {
 0x41e2b0 => {
  { let v: u32 = cpu.r32(0xb128b4u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xb1835cu32); cpu.eax = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x41e302; continue; }
  pc = 0x41e2c4; continue;
 }
 0x41e2c4 => {
  { let v: u32 = cpu.r32(0xb1834cu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xb18350u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xb18354u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xb18358u32); cpu.edx = v; }
  { let v = (cpu.r32(0xcu32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) * cpu.rf64(0x4d5688u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = (cpu.r32(0xcu32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf64(0x4d5688u32); cpu.set_st(0, v); }
  pc = 0x41e314; continue;
 }
 0x41e302 => {
  { let v = (cpu.r32(0xb1834cu32.wrapping_add(cpu.eax.wrapping_mul(4))) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = (cpu.r32(0xb18354u32.wrapping_add(cpu.eax.wrapping_mul(4))) as i32 as f64); cpu.fpush(v); }
  pc = 0x41e314; continue;
 }
 0x41e314 => {
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x0u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0xc9f2b8u32); cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xc98818u32); cpu.edx = v; }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v: u32 = cpu.eax ^ 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xb1835cu32, v); }
  { let v = cpu.st(0).sqrt(); cpu.set_st(0, v); }
  { let v: u32 = 0x0u32; cpu.w32(0xb1834cu32.wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xb1835cu32); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0xb18354u32.wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xad9e50u32); cpu.eax = v; }
  { let v = cpu.st(0) / (cpu.r32(0xcu32.wrapping_add(cpu.esp)) as i32 as f64); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) * cpu.rf32(0x1cu32.wrapping_add(cpu.edx)); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x1cu32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x4d5338u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if !cpu.zf { pc = 0x41e3bd; continue; }
  pc = 0x41e38f; continue;
 }
 0x41e38f => {
  { let v: u32 = cpu.r32(0xc9ca08u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x41e3bd; continue; }
  pc = 0x41e39c; continue;
 }
 0x41e39c => {
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0x4e1498u32; cpu.push(v); }
  cpu.push(0x41e3ba); f_0042d110(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  pc = 0x41e3bd; continue;
 }
 0x41e3bd => {
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x4d5338u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if cpu.zf { pc = 0x41e3fc; continue; }
  pc = 0x41e3e7; continue;
 }
 0x41e3e7 => {
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x4d5338u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if !cpu.zf { pc = 0x41e53b; continue; }
  pc = 0x41e3fc; continue;
 }
 0x41e3fc => {
  { let v: u32 = cpu.r32(0xc98814u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xb06154u32); cpu.edx = v; }
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1cu32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0xc9f490u32); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v = cpu.rf32(0x5021e4u32) - cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x5021e4u32, v); cpu.fpop(); }
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1cu32.wrapping_add(cpu.edx)); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x5021e0u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x5021e0u32, v); cpu.fpop(); }
  if !cpu.zf { pc = 0x41e53b; continue; }
  pc = 0x41e43b; continue;
 }
 0x41e43b => {
  { let v: u32 = cpu.r32(0xc9f370u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x41e4c5; continue; }
  pc = 0x41e44d; continue;
 }
 0x41e44d => {
  { let v: u32 = cpu.r32(0xc9871cu32); cpu.eax = v; }
  { let v: u32 = cpu.r8(0xfu32.wrapping_add(cpu.esi)) as i8 as i32 as u32; cpu.ecx = v; }
  { let v = cpu.st(0) * cpu.rf32(0x1cu32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) + (cpu.r32(0x1cu32.wrapping_add(cpu.esp)) as i32 as f64); cpu.set_st(0, v); }
  cpu.push(0x41e466); f_004c22b8(cpu);
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41e46c); f_0043bbd0(cpu);
  { let v: u32 = cpu.r8(0xeu32.wrapping_add(cpu.esi)) as i8 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xfu32.wrapping_add(cpu.esi), v); }
  { let v = (cpu.r32(0x20u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0xc9881cu32); cpu.eax = v; }
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1cu32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  cpu.push(0x41e48e); f_004c22b8(cpu);
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41e494); f_0043bbd0(cpu);
  { let v: u32 = cpu.r8(0x10u32.wrapping_add(cpu.esi)) as i8 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xeu32.wrapping_add(cpu.esi), v); }
  { let v = (cpu.r32(0x24u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0xb128acu32); cpu.edx = v; }
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1cu32.wrapping_add(cpu.edx)); cpu.set_st(0, v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  cpu.push(0x41e4b7); f_004c22b8(cpu);
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41e4bd); f_0043bbd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x10u32.wrapping_add(cpu.esi), v); }
  pc = 0x41e4d4; continue;
 }
 0x41e4c5 => {
  { let v = cpu.st(0) * cpu.rf32(0x1cu32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0xb18a0cu32) - cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0xb18a0cu32, v); cpu.fpop(); }
  pc = 0x41e4d4; continue;
 }
 0x41e4d4 => {
  { let v: u32 = cpu.r32(0xc9f3b8u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x41e4e9; continue; }
  pc = 0x41e4dd; continue;
 }
 0x41e4dd => {
  { let v: u32 = cpu.r32(0xad9e54u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x41e510; continue; }
  pc = 0x41e4e9; continue;
 }
 0x41e4e9 => {
  { let v: u32 = cpu.r32(0xc9f370u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x41e510; continue; }
  pc = 0x41e4f2; continue;
 }
 0x41e4f2 => {
  { let v: u32 = cpu.r32(0xb06154u32); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1cu32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0xb18a08u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0xb18a08u32, v); cpu.fpop(); }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41e510 => {
  { let v: u32 = cpu.r8(0xeu32.wrapping_add(cpu.esi)) as i8 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0xc9881cu32); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x1cu32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1cu32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  cpu.push(0x41e52f); f_004c22b8(cpu);
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41e535); f_0043bbd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xeu32.wrapping_add(cpu.esi), v); }
  pc = 0x41e53b; continue;
 }
 0x41e53b => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041e540(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41e540); }
 let mut pc: u32 = 0x41e540;
 loop { match pc {
 0x41e540 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = 0xc9f3d4u32; cpu.eax = v; }
  pc = 0x41e54d; continue;
 }
 0x41e54d => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x41e559; continue; }
  pc = 0x41e554; continue;
 }
 0x41e554 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x0u32); }
  if cpu.zf { pc = 0x41e562; continue; }
  pc = 0x41e559; continue;
 }
 0x41e559 => {
  { let v: u8 = 0x1u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u8 = cpu.shl8((cpu.edx as u8), (cpu.ecx & 0xff)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x5u32.wrapping_add(cpu.edi)) | (cpu.edx as u8); cpu.w8(0x5u32.wrapping_add(cpu.edi), v); }
  pc = 0x41e562; continue;
 }
 0x41e562 => {
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax.wrapping_add(0x18u32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.eax, 0xc9f47cu32); }
  if (cpu.sf != cpu.of) { pc = 0x41e54d; continue; }
  pc = 0x41e573; continue;
 }
 0x41e573 => {
  { let v: u32 = cpu.r32(0xc9f298u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xc9f270u32); cpu.ecx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  { let v: u8 = (cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if !cpu.zf { pc = 0x41e591; continue; }
  pc = 0x41e58d; continue;
 }
 0x41e58d => {
  { let v: u8 = cpu.r8(0x5u32.wrapping_add(cpu.edi)) | 0x8u8; cpu.w8(0x5u32.wrapping_add(cpu.edi), v); }
  pc = 0x41e591; continue;
 }
 0x41e591 => {
  { let v: u32 = cpu.r32(0xc9e620u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x41e5a7; continue; }
  pc = 0x41e59a; continue;
 }
 0x41e59a => {
  { let v: u32 = cpu.r32(0xb06164u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x41e5a7; continue; }
  pc = 0x41e5a3; continue;
 }
 0x41e5a3 => {
  { let v: u8 = cpu.or8(cpu.r8(0x5u32.wrapping_add(cpu.edi)), 0x80u8); cpu.w8(0x5u32.wrapping_add(cpu.edi), v); }
  pc = 0x41e5a7; continue;
 }
 0x41e5a7 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041e5b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41e5b0); }
 let mut pc: u32 = 0x41e5b0;
 loop { match pc {
 0x41e5b0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xb131acu32); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0xb18a08u32; cpu.esi = v; }
  { let v: u32 = 0x8u32.wrapping_add(cpu.eax); cpu.edi = v; }
  pc = 0x41e5c6; continue;
 }
 0x41e5c6 => {
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4d56b8u32); cpu.set_st(0, v); }
  cpu.push(0x41e5d3); f_004c22b8(cpu);
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x2u32); cpu.edi = v; }
  { cpu.sub32(cpu.esi, 0xb18a14u32); }
  if (cpu.sf != cpu.of) { pc = 0x41e5c6; continue; }
  pc = 0x41e5e4; continue;
 }
 0x41e5e4 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041e5f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41e5f0); }
 let mut pc: u32 = 0x41e5f0;
 loop { match pc {
 0x41e5f0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x24u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xb18a08u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xb18a0cu32); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x41e60b); f_0041de90(cpu);
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x41e62b); f_0041e540(cpu);
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x41e635); f_0041df60(cpu);
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x41e63f); f_0041e2b0(cpu);
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41e649); f_0041e1d0(cpu);
  { let v = cpu.rf32(0xb18a08u32); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let a = cpu.st(0); let b = cpu.rf32(0x4d56bcu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x41e66f; continue; }
  pc = 0x41e667; continue;
 }
 0x41e667 => {
  { let v = cpu.st(0) + cpu.rf32(0x4d56bcu32); cpu.set_st(0, v); }
  pc = 0x41e68c; continue;
 }
 0x41e66f => {
  { let v = cpu.st(0) - cpu.rf32(0xb18a08u32); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x4d56bcu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x41e692; continue; }
  pc = 0x41e682; continue;
 }
 0x41e682 => {
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x4d56bcu32); cpu.set_st(0, v); }
  pc = 0x41e68c; continue;
 }
 0x41e68c => {
  { let v = cpu.st(0); cpu.wf32(0xb18a08u32, v); cpu.fpop(); }
  pc = 0x41e692; continue;
 }
 0x41e692 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x41e69c); f_0041e5b0(cpu);
  { let v: u32 = cpu.r32(0xb128a4u32); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x41e710; continue; }
  pc = 0x41e6ac; continue;
 }
 0x41e6ac => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x41e6db; continue; }
  pc = 0x41e6b1; continue;
 }
 0x41e6b1 => {
  { let v = cpu.rf32(0xb18a0cu32); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x8u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x41e6c2); f_004c22b8(cpu);
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v: u32 = cpu.eax ^ cpu.edx; cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x8u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x41e6d8); f_00423e90(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x41e6db; continue;
 }
 0x41e6db => {
  { let v: u32 = cpu.r32(0xb128a4u32); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.eax)), 0x2u32); }
  if !cpu.zf { pc = 0x41e710; continue; }
  pc = 0x41e6e6; continue;
 }
 0x41e6e6 => {
  { let v = cpu.rf32(0xb18a08u32); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x4u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x41e6f7); f_004c22b8(cpu);
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v: u32 = cpu.eax ^ cpu.edx; cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x8u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x41e70d); f_00423e90(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x41e710; continue;
 }
 0x41e710 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x5u32; cpu.ecx = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x24u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041e730(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41e730); }
 let mut pc: u32 = 0x41e730;
 loop { match pc {
 0x41e730 => {
  { let v: u32 = cpu.r32(0xb06160u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x14u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0x7u32); }
  if (cpu.sf != cpu.of) { pc = 0x41e79d; continue; }
  pc = 0x41e73d; continue;
 }
 0x41e73d => {
  { let v: u32 = cpu.r32(0xad6c88u32); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xc9f278u32); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.esi); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.sub32(cpu.eax, 0xc8u32); }
  { let v: u32 = cpu.eax; cpu.w32(0xc9f2b8u32, v); }
  if (cpu.cf || cpu.zf) { pc = 0x41e765; continue; }
  pc = 0x41e75b; continue;
 }
 0x41e75b => {
  { let v: u32 = 0xc8u32; cpu.w32(0xc9f2b8u32, v); }
  pc = 0x41e765; continue;
 }
 0x41e765 => {
  { let v: u32 = cpu.r32(0xb18884u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xc9f278u32, v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xb18884u32, v); }
  { let v: u32 = cpu.eax & 0x3fu32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41e785); f_0041e5f0(cpu);
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0xb18384u32.wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = 0x5u32; cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x41e79d; continue;
 }
 0x41e79d => {
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041e7b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41e7b0); }
 let mut pc: u32 = 0x41e7b0;
 loop { match pc {
 0x41e7b0 => {
  { let v: u32 = cpu.r32(0xafa108u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.zf { pc = 0x41e88a; continue; }
  pc = 0x41e7bf; continue;
 }
 0x41e7bf => {
  { let v: u32 = cpu.r32(0xb06160u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x9u32); }
  if cpu.zf { pc = 0x41e88a; continue; }
  pc = 0x41e7cd; continue;
 }
 0x41e7cd => {
  { cpu.sub32(cpu.eax, 0x8u32); }
  if cpu.zf { pc = 0x41e7ef; continue; }
  pc = 0x41e7d2; continue;
 }
 0x41e7d2 => {
  { cpu.sub32(cpu.eax, 0x7u32); }
  if cpu.zf { pc = 0x41e7ef; continue; }
  pc = 0x41e7d7; continue;
 }
 0x41e7d7 => {
  { let v: u32 = cpu.r32(0xb06208u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xad9e80u32); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x3e8u32); }
  if (cpu.sf != cpu.of) { pc = 0x41e88a; continue; }
  pc = 0x41e7ef; continue;
 }
 0x41e7ef => {
  { cpu.sub32(cpu.r32(0xafa12cu32), 0x2u32); }
  if !cpu.zf { pc = 0x41e800; continue; }
  pc = 0x41e7f8; continue;
 }
 0x41e7f8 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41e800 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x14u32); cpu.esp = v; }
  { let v: u32 = 0x5u32; cpu.ecx = v; }
  { let v: u32 = 0xafa12cu32; cpu.esi = v; }
  { let v: u32 = cpu.esp; cpu.edi = v; }
  { cpu.movs(4, true); }
  cpu.push(0x41e816); f_00459ac0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x41e825; continue; }
  pc = 0x41e81d; continue;
 }
 0x41e81d => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41e825 => {
  { let v: u32 = cpu.r32(0xb128b8u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xfu32); }
  if (cpu.sf == cpu.of) { pc = 0x41e83a; continue; }
  pc = 0x41e833; continue;
 }
 0x41e833 => {
  { let v = 0x4e14b8u32; cpu.push(v); }
  pc = 0x41e844; continue;
 }
 0x41e83a => {
  { cpu.sub32(cpu.eax, 0x64u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41e851; continue; }
  pc = 0x41e83f; continue;
 }
 0x41e83f => {
  { let v = 0x4e14b4u32; cpu.push(v); }
  pc = 0x41e844; continue;
 }
 0x41e844 => {
  { let v = 0x4e14a4u32; cpu.push(v); }
  cpu.push(0x41e84e); f_0042f2a0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x41e851; continue;
 }
 0x41e851 => {
  { let v: u32 = cpu.r32(0xafa148u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xb128b8u32); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xb06208u32); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xb18890u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.edi = v; }
  { let v: u32 = 0x3e8u32; cpu.eax = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.idiv32(v); }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.edi); cpu.ecx = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  { let v: u8 = ((cpu.sf == cpu.of)) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41e88a => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041e890(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41e890); }
 let mut pc: u32 = 0x41e890;
 loop { match pc {
 0x41e890 => {
  { let v: u32 = 0xc030u32; cpu.eax = v; }
  cpu.push(0x41e89a); f_004c2920(cpu);
  { let v: u32 = cpu.r32(0xafa108u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x41eaed; continue; }
  pc = 0x41e8a7; continue;
 }
 0x41e8a7 => {
  { cpu.sub32(cpu.r32(0xb06160u32), 0x9u32); }
  if cpu.zf { pc = 0x41eaed; continue; }
  pc = 0x41e8b4; continue;
 }
 0x41e8b4 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x3cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = 0xc000u32; cpu.push(v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x34u32.wrapping_add(cpu.esp); cpu.ebp = v; }
  cpu.push(0x41e8e5); f_00439310(cpu);
  { let v: u32 = cpu.r32(0xb18a14u32); cpu.eax = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x41e8f5); f_00439620(cpu);
  { let v: u32 = cpu.r32(0xae9fb0u32); cpu.edx = v; }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41e906); f_00439620(cpu);
  { let v: u32 = cpu.r32(0xae9fb4u32); cpu.ecx = v; }
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x41e917); f_00439620(cpu);
  { let v: u32 = cpu.r32(0xad9facu32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x24u32); cpu.esp = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xad9fa8u32); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x41e967; continue; }
  pc = 0x41e92b; continue;
 }
 0x41e92b => {
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x41e937); f_004395e0(cpu);
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x41e942); f_00439620(cpu);
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x3fu32; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 10u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0xad9fb0u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x41e95a); f_00439660(cpu);
  { let v: u32 = cpu.r32(0xad9fa8u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41e92b; continue; }
  pc = 0x41e967; continue;
 }
 0x41e967 => {
  { let v: u32 = cpu.r32(0xad9e5cu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x41e97b; continue; }
  pc = 0x41e974; continue;
 }
 0x41e974 => {
  { let v = 0x4df958u32; cpu.push(v); }
  pc = 0x41e985; continue;
 }
 0x41e97b => {
  { cpu.sub32(cpu.eax, 0x5u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41e992; continue; }
  pc = 0x41e980; continue;
 }
 0x41e980 => {
  { let v = 0x4e14ecu32; cpu.push(v); }
  pc = 0x41e985; continue;
 }
 0x41e985 => {
  { let v = 0x4e14dcu32; cpu.push(v); }
  cpu.push(0x41e98f); f_0042f2a0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x41e992; continue;
 }
 0x41e992 => {
  { let v: u32 = cpu.r32(0xad9e5cu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xafa148u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.r32(0xb18884u32); cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.r32(0x20u32.wrapping_add(cpu.edx))); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.r32(0xb18888u32.wrapping_add(cpu.eax.wrapping_mul(4)))); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x20u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41e9d0; continue; }
  pc = 0x41e9bc; continue;
 }
 0x41e9bc => {
  { let v = 0x4e14c4u32; cpu.push(v); }
  { let v: u32 = 0x20u32; cpu.esi = v; }
  cpu.push(0x41e9cb); f_0042d110(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x41e9d9; continue;
 }
 0x41e9d0 => {
  { cpu.sub32(cpu.esi, 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x41ea85; continue; }
  pc = 0x41e9d9; continue;
 }
 0x41e9d9 => {
  { let v: u32 = cpu.r32(0xb128a8u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x41e9f4; continue; }
  pc = 0x41e9e6; continue;
 }
 0x41e9e6 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x4e14bcu32; cpu.push(v); }
  cpu.push(0x41e9f1); f_0042d110(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x41e9f4; continue;
 }
 0x41e9f4 => {
  { let v: u32 = cpu.r32(0xc9ca10u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x41ea2b; continue; }
  pc = 0x41ea01; continue;
 }
 0x41ea01 => {
  { let v: u32 = cpu.r32(0xb128c4u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x41ea2b; continue; }
  pc = 0x41ea0a; continue;
 }
 0x41ea0a => {
  { let v: u32 = cpu.r32(0xafa10cu32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x41ea2b; continue; }
  pc = 0x41ea13; continue;
 }
 0x41ea13 => {
  { let v: u32 = cpu.r32(0xae9fb0u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xb128d4u32); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.zf { pc = 0x41ea2b; continue; }
  pc = 0x41ea22; continue;
 }
 0x41ea22 => {
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  pc = 0x41ea32; continue;
 }
 0x41ea2b => {
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = 0x3u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  pc = 0x41ea32; continue;
 }
 0x41ea32 => {
  cpu.push(0x41ea37); f_004395e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41ea46); f_004395e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41ea7e; continue; }
  pc = 0x41ea4f; continue;
 }
 0x41ea4f => {
  { let v: u32 = cpu.r32(0xb18884u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.esi); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edi.wrapping_mul(1)); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x3fu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = 0xb18384u32.wrapping_add(cpu.edx.wrapping_mul(4)); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41ea74); f_00439960(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.esi); }
  { let v: u32 = cpu.ebx; cpu.ebp = v; }
  if (cpu.sf != cpu.of) { pc = 0x41ea4f; continue; }
  pc = 0x41ea7e; continue;
 }
 0x41ea7e => {
  { let v: u32 = cpu.r32(0xafa148u32); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x41ea85; continue;
 }
 0x41ea85 => {
  { let v: u32 = cpu.ecx & 0x1fu32; cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xb06208u32); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xb18890u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xb1888cu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xb18884u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xb18888u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xb128a8u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xad9e80u32, v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x41ead6; continue; }
  pc = 0x41eac4; continue;
 }
 0x41eac4 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x4e12d0u32; cpu.push(v); }
  cpu.push(0x41ead3); f_0042d110(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x41ead6; continue;
 }
 0x41ead6 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0xafa124u32; cpu.push(v); }
  cpu.push(0x41eaea); f_0043ae20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x41eaed; continue;
 }
 0x41eaed => {
  { let v: u32 = cpu.add32(cpu.esp, 0xc030u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041eb00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41eb00); }
 let mut pc: u32 = 0x41eb00;
 loop { match pc {
 0x41eb00 => {
  { cpu.sub32(cpu.r32(0xb06160u32), 0x5u32); }
  if (cpu.sf != cpu.of) { pc = 0x41eb4a; continue; }
  pc = 0x41eb09; continue;
 }
 0x41eb09 => {
  { let v: u32 = cpu.r32(0xad6660u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x41eb22; continue; }
  pc = 0x41eb15; continue;
 }
 0x41eb15 => {
  { let v: u32 = cpu.r32(0xad6c80u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x41eb4a; continue; }
  pc = 0x41eb22; continue;
 }
 0x41eb22 => {
  cpu.push(0x41eb27); f_0041e730(cpu);
  cpu.push(0x41eb2c); f_0041e7b0(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x41eb4b; continue; }
  pc = 0x41eb30; continue;
 }
 0x41eb30 => {
  { let v: u32 = cpu.r32(0xb128a8u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x41eb4a; continue; }
  pc = 0x41eb3d; continue;
 }
 0x41eb3d => {
  { let v = 0x4e14f0u32; cpu.push(v); }
  cpu.push(0x41eb47); f_0042d110(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x41eb4a; continue;
 }
 0x41eb4a => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41eb4b => {
  f_0041e890(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041eb50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41eb50); }
 let mut pc: u32 = 0x41eb50;
 loop { match pc {
 0x41eb50 => {
  { let v = 0x41de70u32; cpu.push(v); }
  { let v = 0x4e172cu32; cpu.push(v); }
  cpu.push(0x41eb5f); f_0042cd30(cpu);
  { let v = 0x41dbf0u32; cpu.push(v); }
  { let v = 0x4e1724u32; cpu.push(v); }
  cpu.push(0x41eb6e); f_0042cd30(cpu);
  { let v = 0x41dc00u32; cpu.push(v); }
  { let v = 0x4e171cu32; cpu.push(v); }
  cpu.push(0x41eb7d); f_0042cd30(cpu);
  { let v = 0x41dc10u32; cpu.push(v); }
  { let v = 0x4e1710u32; cpu.push(v); }
  cpu.push(0x41eb8c); f_0042cd30(cpu);
  { let v = 0x41dc20u32; cpu.push(v); }
  { let v = 0x4e1704u32; cpu.push(v); }
  cpu.push(0x41eb9b); f_0042cd30(cpu);
  { let v = 0x41dc30u32; cpu.push(v); }
  { let v = 0x4e16fcu32; cpu.push(v); }
  cpu.push(0x41ebaa); f_0042cd30(cpu);
  { let v = 0x41dc40u32; cpu.push(v); }
  { let v = 0x4e16f4u32; cpu.push(v); }
  cpu.push(0x41ebb9); f_0042cd30(cpu);
  { let v = 0x41dc50u32; cpu.push(v); }
  { let v = 0x4e16ecu32; cpu.push(v); }
  cpu.push(0x41ebc8); f_0042cd30(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x40u32); cpu.esp = v; }
  { let v = 0x41dc60u32; cpu.push(v); }
  { let v = 0x4e16e4u32; cpu.push(v); }
  cpu.push(0x41ebda); f_0042cd30(cpu);
  { let v = 0x41dc70u32; cpu.push(v); }
  { let v = 0x4e16d8u32; cpu.push(v); }
  cpu.push(0x41ebe9); f_0042cd30(cpu);
  { let v = 0x41dc80u32; cpu.push(v); }
  { let v = 0x4e16ccu32; cpu.push(v); }
  cpu.push(0x41ebf8); f_0042cd30(cpu);
  { let v = 0x41dc90u32; cpu.push(v); }
  { let v = 0x4e16c4u32; cpu.push(v); }
  cpu.push(0x41ec07); f_0042cd30(cpu);
  { let v = 0x41dca0u32; cpu.push(v); }
  { let v = 0x4e16bcu32; cpu.push(v); }
  cpu.push(0x41ec16); f_0042cd30(cpu);
  { let v = 0x41dcb0u32; cpu.push(v); }
  { let v = 0x4e16b4u32; cpu.push(v); }
  cpu.push(0x41ec25); f_0042cd30(cpu);
  { let v = 0x41dcc0u32; cpu.push(v); }
  { let v = 0x4e16acu32; cpu.push(v); }
  cpu.push(0x41ec34); f_0042cd30(cpu);
  { let v = 0x41dcd0u32; cpu.push(v); }
  { let v = 0x4e16a0u32; cpu.push(v); }
  cpu.push(0x41ec43); f_0042cd30(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x40u32); cpu.esp = v; }
  { let v = 0x41dce0u32; cpu.push(v); }
  { let v = 0x4e1694u32; cpu.push(v); }
  cpu.push(0x41ec55); f_0042cd30(cpu);
  { let v = 0x41dd60u32; cpu.push(v); }
  { let v = 0x4e168cu32; cpu.push(v); }
  cpu.push(0x41ec64); f_0042cd30(cpu);
  { let v = 0x41dd70u32; cpu.push(v); }
  { let v = 0x4e1684u32; cpu.push(v); }
  cpu.push(0x41ec73); f_0042cd30(cpu);
  { let v = 0x41dcf0u32; cpu.push(v); }
  { let v = 0x4e1678u32; cpu.push(v); }
  cpu.push(0x41ec82); f_0042cd30(cpu);
  { let v = 0x41dd00u32; cpu.push(v); }
  { let v = 0x4e166cu32; cpu.push(v); }
  cpu.push(0x41ec91); f_0042cd30(cpu);
  { let v = 0x41dd10u32; cpu.push(v); }
  { let v = 0x4e1660u32; cpu.push(v); }
  cpu.push(0x41eca0); f_0042cd30(cpu);
  { let v = 0x41dd20u32; cpu.push(v); }
  { let v = 0x4e1654u32; cpu.push(v); }
  cpu.push(0x41ecaf); f_0042cd30(cpu);
  { let v = 0x41dda0u32; cpu.push(v); }
  { let v = 0x4df700u32; cpu.push(v); }
  cpu.push(0x41ecbe); f_0042cd30(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x40u32); cpu.esp = v; }
  { let v = 0x41ddb0u32; cpu.push(v); }
  { let v = 0x4e1644u32; cpu.push(v); }
  cpu.push(0x41ecd0); f_0042cd30(cpu);
  { let v = 0x41ddc0u32; cpu.push(v); }
  { let v = 0x4df71cu32; cpu.push(v); }
  cpu.push(0x41ecdf); f_0042cd30(cpu);
  { let v = 0x41dd30u32; cpu.push(v); }
  { let v = 0x4e1638u32; cpu.push(v); }
  cpu.push(0x41ecee); f_0042cd30(cpu);
  { let v = 0x41ddd0u32; cpu.push(v); }
  { let v = 0x4e1630u32; cpu.push(v); }
  cpu.push(0x41ecfd); f_0042cd30(cpu);
  { let v = 0x41dde0u32; cpu.push(v); }
  { let v = 0x4e1628u32; cpu.push(v); }
  cpu.push(0x41ed0c); f_0042cd30(cpu);
  { let v = 0x41de10u32; cpu.push(v); }
  { let v = 0x4e161cu32; cpu.push(v); }
  cpu.push(0x41ed1b); f_0042cd30(cpu);
  { let v = 0x41de20u32; cpu.push(v); }
  { let v = 0x4e1610u32; cpu.push(v); }
  cpu.push(0x41ed2a); f_0042cd30(cpu);
  { let v = 0x41de30u32; cpu.push(v); }
  { let v = 0x4e1608u32; cpu.push(v); }
  cpu.push(0x41ed39); f_0042cd30(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x40u32); cpu.esp = v; }
  { let v = 0x41de40u32; cpu.push(v); }
  { let v = 0x4e1600u32; cpu.push(v); }
  cpu.push(0x41ed4b); f_0042cd30(cpu);
  { let v = 0x41dd40u32; cpu.push(v); }
  { let v = 0x4e15f8u32; cpu.push(v); }
  cpu.push(0x41ed5a); f_0042cd30(cpu);
  { let v = 0x41dd50u32; cpu.push(v); }
  { let v = 0x4e15f0u32; cpu.push(v); }
  cpu.push(0x41ed69); f_0042cd30(cpu);
  { let v = 0x41dda0u32; cpu.push(v); }
  { let v = 0x4e15e4u32; cpu.push(v); }
  cpu.push(0x41ed78); f_0042cd30(cpu);
  { let v = 0x41ddb0u32; cpu.push(v); }
  { let v = 0x4e15d8u32; cpu.push(v); }
  cpu.push(0x41ed87); f_0042cd30(cpu);
  { let v = 0x41ddc0u32; cpu.push(v); }
  { let v = 0x4e15ccu32; cpu.push(v); }
  cpu.push(0x41ed96); f_0042cd30(cpu);
  { let v = 0x41dd30u32; cpu.push(v); }
  { let v = 0x4e15c0u32; cpu.push(v); }
  cpu.push(0x41eda5); f_0042cd30(cpu);
  { let v = 0x41ddd0u32; cpu.push(v); }
  { let v = 0x4e15b4u32; cpu.push(v); }
  cpu.push(0x41edb4); f_0042cd30(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x40u32); cpu.esp = v; }
  { let v = 0x41dde0u32; cpu.push(v); }
  { let v = 0x4e15a8u32; cpu.push(v); }
  cpu.push(0x41edc6); f_0042cd30(cpu);
  { let v = 0x41ddf0u32; cpu.push(v); }
  { let v = 0x4e159cu32; cpu.push(v); }
  cpu.push(0x41edd5); f_0042cd30(cpu);
  { let v = 0x41de00u32; cpu.push(v); }
  { let v = 0x4e1590u32; cpu.push(v); }
  cpu.push(0x41ede4); f_0042cd30(cpu);
  { let v = 0x41de10u32; cpu.push(v); }
  { let v = 0x4e1584u32; cpu.push(v); }
  cpu.push(0x41edf3); f_0042cd30(cpu);
  { let v = 0x41de20u32; cpu.push(v); }
  { let v = 0x4e1578u32; cpu.push(v); }
  cpu.push(0x41ee02); f_0042cd30(cpu);
  { let v = 0x41de30u32; cpu.push(v); }
  { let v = 0x4e156cu32; cpu.push(v); }
  cpu.push(0x41ee11); f_0042cd30(cpu);
  { let v = 0x41de40u32; cpu.push(v); }
  { let v = 0x4e1560u32; cpu.push(v); }
  cpu.push(0x41ee20); f_0042cd30(cpu);
  { let v = 0x41de50u32; cpu.push(v); }
  { let v = 0x4e1554u32; cpu.push(v); }
  cpu.push(0x41ee2f); f_0042cd30(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x40u32); cpu.esp = v; }
  { let v = 0x41de60u32; cpu.push(v); }
  { let v = 0x4e1548u32; cpu.push(v); }
  cpu.push(0x41ee41); f_0042cd30(cpu);
  { let v = 0x41da10u32; cpu.push(v); }
  { let v = 0x4e1540u32; cpu.push(v); }
  cpu.push(0x41ee50); f_0042cd30(cpu);
  { let v = 0x41da20u32; cpu.push(v); }
  { let v = 0x4e1538u32; cpu.push(v); }
  cpu.push(0x41ee5f); f_0042cd30(cpu);
  { let v = 0x41d960u32; cpu.push(v); }
  { let v = 0x4e1528u32; cpu.push(v); }
  cpu.push(0x41ee6e); f_0042cd30(cpu);
  { let v = 0x41dd80u32; cpu.push(v); }
  { let v = 0x4e151cu32; cpu.push(v); }
  cpu.push(0x41ee7d); f_0042cd30(cpu);
  { let v = 0x41dd90u32; cpu.push(v); }
  { let v = 0x4e1510u32; cpu.push(v); }
  cpu.push(0x41ee8c); f_0042cd30(cpu);
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x4df958u32; cpu.push(v); }
  { let v = 0x4e1504u32; cpu.push(v); }
  cpu.push(0x41ee9d); f_0042ee00(cpu);
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x4df958u32; cpu.push(v); }
  { let v = 0x4e14f4u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xc9ca10u32, v); }
  cpu.push(0x41eeb3); f_0042ee00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x48u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xb128a4u32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041eec0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41eec0); }
 let mut pc: u32 = 0x41eec0;
 loop { match pc {
 0x41eec0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1bu32); }
  if cpu.zf { pc = 0x41eed5; continue; }
  pc = 0x41eec9; continue;
 }
 0x41eec9 => {
  { cpu.sub32(cpu.eax, 0xdu32); }
  if cpu.zf { pc = 0x41eed5; continue; }
  pc = 0x41eece; continue;
 }
 0x41eece => {
  { cpu.sub32(cpu.eax, 0xa9u32); }
  if !cpu.zf { pc = 0x41eee1; continue; }
  pc = 0x41eed5; continue;
 }
 0x41eed5 => {
  { let v: u32 = cpu.r32(0xb06164u32); cpu.eax = v; }
  { let v: u8 = cpu.and8((cpu.eax as u8), 0xfbu8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax; cpu.w32(0xb06164u32, v); }
  pc = 0x41eee1; continue;
 }
 0x41eee1 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041eef0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41eef0); }
 let mut pc: u32 = 0x41eef0;
 loop { match pc {
 0x41eef0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v = cpu.esi; cpu.push(v); }
  if cpu.zf { pc = 0x41efb5; continue; }
  pc = 0x41eefe; continue;
 }
 0x41eefe => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x41efb5; continue; }
  pc = 0x41ef08; continue;
 }
 0x41ef08 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.ebx)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x41ef15; continue; }
  pc = 0x41ef0f; continue;
 }
 0x41ef0f => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = (cpu.eax as u8) as i8 as i32 as u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41ef15 => {
  { cpu.sub8((cpu.eax as u8), 0x30u8); }
  if !cpu.zf { pc = 0x41ef8d; continue; }
  pc = 0x41ef19; continue;
 }
 0x41ef19 => {
  { cpu.sub8((cpu.ecx as u8), 0x78u8); }
  if !cpu.zf { pc = 0x41ef8d; continue; }
  pc = 0x41ef1e; continue;
 }
 0x41ef1e => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, 0x4u32); }
  if !cpu.zf { pc = 0x41ef8d; continue; }
  pc = 0x41ef31; continue;
 }
 0x41ef31 => {
  { let v: u32 = cpu.r8(0x2u32.wrapping_add(cpu.ebx)) as i8 as i32 as u32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x30u32); }
  if (cpu.sf != cpu.of) { pc = 0x41ef44; continue; }
  pc = 0x41ef3a; continue;
 }
 0x41ef3a => {
  { cpu.sub32(cpu.eax, 0x39u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x41ef44; continue; }
  pc = 0x41ef3f; continue;
 }
 0x41ef3f => {
  { let v: u32 = cpu.eax.wrapping_sub(0x30u32); cpu.eax = v; }
  pc = 0x41ef55; continue;
 }
 0x41ef44 => {
  { cpu.sub32(cpu.eax, 0x61u32); }
  if (cpu.sf != cpu.of) { pc = 0x41ef53; continue; }
  pc = 0x41ef49; continue;
 }
 0x41ef49 => {
  { cpu.sub32(cpu.eax, 0x66u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x41ef53; continue; }
  pc = 0x41ef4e; continue;
 }
 0x41ef4e => {
  { let v: u32 = cpu.eax.wrapping_sub(0x57u32); cpu.eax = v; }
  pc = 0x41ef55; continue;
 }
 0x41ef53 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x41ef55; continue;
 }
 0x41ef55 => {
  { let v: u32 = cpu.r8(0x3u32.wrapping_add(cpu.ebx)) as i8 as i32 as u32; cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x30u32); }
  if (cpu.sf != cpu.of) { pc = 0x41ef6e; continue; }
  pc = 0x41ef5e; continue;
 }
 0x41ef5e => {
  { cpu.sub32(cpu.ecx, 0x39u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x41ef6e; continue; }
  pc = 0x41ef63; continue;
 }
 0x41ef63 => {
  { let v: u32 = cpu.ecx.wrapping_sub(0x30u32); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 4u32); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41ef6e => {
  { cpu.sub32(cpu.ecx, 0x61u32); }
  if (cpu.sf != cpu.of) { pc = 0x41ef83; continue; }
  pc = 0x41ef73; continue;
 }
 0x41ef73 => {
  { cpu.sub32(cpu.ecx, 0x66u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x41ef83; continue; }
  pc = 0x41ef78; continue;
 }
 0x41ef78 => {
  { let v: u32 = cpu.ecx.wrapping_sub(0x57u32); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 4u32); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41ef83 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 4u32); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41ef8d => {
  { let v: u32 = cpu.r32(0x4e1738u32); cpu.eax = v; }
  { let v: u32 = 0x4e1738u32; cpu.esi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x41efb5; continue; }
  pc = 0x41ef9b; continue;
 }
 0x41ef9b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x41efa4); f_0043de00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x41efbb; continue; }
  pc = 0x41efab; continue;
 }
 0x41efab => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x8u32); cpu.esi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x41ef9b; continue; }
  pc = 0x41efb5; continue;
 }
 0x41efb5 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41efbb => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041efd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41efd0); }
 let mut pc: u32 = 0x41efd0;
 loop { match pc {
 0x41efd0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.sub32(cpu.ecx, 0xffffffffu32); }
  if !cpu.zf { pc = 0x41efe1; continue; }
  pc = 0x41efda; continue;
 }
 0x41efda => {
  { let v: u32 = 0x4e1e0cu32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41efe1 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { cpu.sub32(cpu.ecx, cpu.edx); }
  if (cpu.sf != cpu.of) { pc = 0x41f086; continue; }
  pc = 0x41efeb; continue;
 }
 0x41efeb => {
  { cpu.sub32(cpu.ecx, 0xffu32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x41f086; continue; }
  pc = 0x41eff7; continue;
 }
 0x41eff7 => {
  { cpu.sub32(cpu.ecx, 0x20u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41f01e; continue; }
  pc = 0x41effc; continue;
 }
 0x41effc => {
  { cpu.sub32(cpu.ecx, 0x7fu32); }
  if (cpu.sf == cpu.of) { pc = 0x41f01e; continue; }
  pc = 0x41f001; continue;
 }
 0x41f001 => {
  { cpu.sub32(cpu.ecx, 0x22u32); }
  if cpu.zf { pc = 0x41f01e; continue; }
  pc = 0x41f006; continue;
 }
 0x41f006 => {
  { cpu.sub32(cpu.ecx, 0x3bu32); }
  if cpu.zf { pc = 0x41f01e; continue; }
  pc = 0x41f00b; continue;
 }
 0x41f00b => {
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x50218cu32, v); }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x50218du32, v); }
  { let v: u32 = 0x50218cu32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41f01e => {
  { let v: u32 = cpu.r32(0x4e1738u32); cpu.esi = v; }
  { let v: u32 = 0x4e1738u32; cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.edx); }
  if cpu.zf { pc = 0x41f03c; continue; }
  pc = 0x41f02d; continue;
 }
 0x41f02d => {
  { cpu.sub32(cpu.ecx, cpu.r32(0x4u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x41f05b; continue; }
  pc = 0x41f032; continue;
 }
 0x41f032 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x8u32); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.edx); }
  if !cpu.zf { pc = 0x41f02d; continue; }
  pc = 0x41f03c; continue;
 }
 0x41f03c => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0xfu32; cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 4u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x9u32); }
  { let v: u8 = 0x30u8; cpu.w8(0x50218cu32, v); }
  { let v: u8 = 0x78u8; cpu.w8(0x50218du32, v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41f05f; continue; }
  pc = 0x41f057; continue;
 }
 0x41f057 => {
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x57u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x41f061; continue;
 }
 0x41f05b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41f05f => {
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x30u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x41f061; continue;
 }
 0x41f061 => {
  { cpu.sub32(cpu.ecx, 0x9u32); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x50218eu32, v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41f070; continue; }
  pc = 0x41f06b; continue;
 }
 0x41f06b => {
  { let v: u8 = cpu.add8((cpu.ecx as u8), 0x57u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  pc = 0x41f073; continue;
 }
 0x41f070 => {
  { let v: u8 = cpu.add8((cpu.ecx as u8), 0x30u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  pc = 0x41f073; continue;
 }
 0x41f073 => {
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x50218fu32, v); }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x502190u32, v); }
  { let v: u32 = 0x50218cu32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41f086 => {
  { let v: u32 = 0x4e1dfcu32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041f090(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41f090); }
 let mut pc: u32 = 0x41f090;
 loop { match pc {
 0x41f090 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x41f0d2; continue; }
  pc = 0x41f099; continue;
 }
 0x41f099 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xc9ce28u32.wrapping_add(cpu.esi.wrapping_mul(4))); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x41f0b1; continue; }
  pc = 0x41f0a8; continue;
 }
 0x41f0a8 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41f0ae); f_00438de0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x41f0b1; continue;
 }
 0x41f0b1 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41f0bb); f_0042d740(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xc9ce28u32.wrapping_add(cpu.esi.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xad6540u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u8 = cpu.or8((cpu.eax as u8), 0x1u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax; cpu.w32(0xad6540u32, v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x41f0d2; continue;
 }
 0x41f0d2 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041f0e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41f0e0); }
 let mut pc: u32 = 0x41f0e0;
 loop { match pc {
 0x41f0e0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x41f122; continue; }
  pc = 0x41f0e9; continue;
 }
 0x41f0e9 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xc9da28u32.wrapping_add(cpu.esi.wrapping_mul(4))); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x41f101; continue; }
  pc = 0x41f0f8; continue;
 }
 0x41f0f8 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41f0fe); f_00438de0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x41f101; continue;
 }
 0x41f101 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41f10b); f_0042d740(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xc9da28u32.wrapping_add(cpu.esi.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xad6540u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u8 = cpu.or8((cpu.eax as u8), 0x1u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax; cpu.w32(0xad6540u32, v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x41f122; continue;
 }
 0x41f122 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041f130(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41f130); }
 let mut pc: u32 = 0x41f130;
 loop { match pc {
 0x41f130 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x41f172; continue; }
  pc = 0x41f139; continue;
 }
 0x41f139 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xc9e648u32.wrapping_add(cpu.esi.wrapping_mul(4))); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x41f151; continue; }
  pc = 0x41f148; continue;
 }
 0x41f148 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41f14e); f_00438de0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x41f151; continue;
 }
 0x41f151 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41f15b); f_0042d740(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xc9e648u32.wrapping_add(cpu.esi.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xad6540u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u8 = cpu.or8((cpu.eax as u8), 0x1u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax; cpu.w32(0xad6540u32, v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x41f172; continue;
 }
 0x41f172 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041f180(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41f180); }
 let mut pc: u32 = 0x41f180;
 loop { match pc {
 0x41f180 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x41f18f; continue; }
  pc = 0x41f189; continue;
 }
 0x41f189 => {
  { let v: u32 = 0x500a98u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41f18f => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xc9ce28u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041f1a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41f1a0); }
 let mut pc: u32 = 0x41f1a0;
 loop { match pc {
 0x41f1a0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = 0xc9ce28u32; cpu.esi = v; }
  pc = 0x41f1ae; continue;
 }
 0x41f1ae => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x41f1c2; continue; }
  pc = 0x41f1b4; continue;
 }
 0x41f1b4 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x41f1bb); f_004c3c10(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x41f1d7; continue; }
  pc = 0x41f1c2; continue;
 }
 0x41f1c2 => {
  { let v: u32 = cpu.esi.wrapping_add(0xcu32); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.esi, 0xc9da28u32); }
  if (cpu.sf != cpu.of) { pc = 0x41f1ae; continue; }
  pc = 0x41f1ce; continue;
 }
 0x41f1ce => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = 0x4e1e1cu32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41f1d7 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x41f1dd); f_0041efd0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041f1f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41f1f0); }
 let mut pc: u32 = 0x41f1f0;
 loop { match pc {
 0x41f1f0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = 0xc9ce28u32; cpu.esi = v; }
  pc = 0x41f210; continue;
 }
 0x41f210 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x41f22f; continue; }
  pc = 0x41f216; continue;
 }
 0x41f216 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41f221); f_004c3c10(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x41f22f; continue; }
  pc = 0x41f228; continue;
 }
 0x41f228 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ebx)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x41f240; continue; }
  pc = 0x41f22d; continue;
 }
 0x41f22d => {
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x41f22f; continue;
 }
 0x41f22f => {
  { let v: u32 = cpu.esi.wrapping_add(0xcu32); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.esi, 0xc9da28u32); }
  if (cpu.sf != cpu.of) { pc = 0x41f210; continue; }
  pc = 0x41f23b; continue;
 }
 0x41f23b => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41f240 => {
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041f250(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41f250); }
 let mut pc: u32 = 0x41f250;
 loop { match pc {
 0x41f250 => {
  cpu.push(0x41f255); f_0042cb50(cpu);
  { cpu.sub32(cpu.eax, 0x2u32); }
  if cpu.zf { pc = 0x41f268; continue; }
  pc = 0x41f25a; continue;
 }
 0x41f25a => {
  { let v = 0x4e1e44u32; cpu.push(v); }
  cpu.push(0x41f264); f_0042d110(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41f268 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x41f26f); f_0042cb60(cpu);
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41f275); f_0041eef0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x41f293; continue; }
  pc = 0x41f27d; continue;
 }
 0x41f27d => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x41f284); f_0042cb60(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4e1e2cu32; cpu.push(v); }
  cpu.push(0x41f28f); f_0042d110(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41f293 => {
  { let v = 0x500a98u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41f29e); f_0041f090(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041f2b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41f2b0); }
 let mut pc: u32 = 0x41f2b0;
 loop { match pc {
 0x41f2b0 => {
  cpu.push(0x41f2b5); f_0042cb50(cpu);
  { cpu.sub32(cpu.eax, 0x2u32); }
  if cpu.zf { pc = 0x41f2c8; continue; }
  pc = 0x41f2ba; continue;
 }
 0x41f2ba => {
  { let v = 0x4e1e70u32; cpu.push(v); }
  cpu.push(0x41f2c4); f_0042d110(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41f2c8 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x41f2cf); f_0042cb60(cpu);
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41f2d5); f_0041eef0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x41f2f3; continue; }
  pc = 0x41f2dd; continue;
 }
 0x41f2dd => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x41f2e4); f_0042cb60(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4e1e2cu32; cpu.push(v); }
  cpu.push(0x41f2ef); f_0042d110(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41f2f3 => {
  { let v = 0x500a98u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41f2fe); f_0041f0e0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041f310(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41f310); }
 let mut pc: u32 = 0x41f310;
 loop { match pc {
 0x41f310 => {
  cpu.push(0x41f315); f_0042cb50(cpu);
  { cpu.sub32(cpu.eax, 0x2u32); }
  if cpu.zf { pc = 0x41f328; continue; }
  pc = 0x41f31a; continue;
 }
 0x41f31a => {
  { let v = 0x4e1ea0u32; cpu.push(v); }
  cpu.push(0x41f324); f_0042d110(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41f328 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x41f32f); f_0042cb60(cpu);
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41f335); f_0041eef0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x41f353; continue; }
  pc = 0x41f33d; continue;
 }
 0x41f33d => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x41f344); f_0042cb60(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4e1e2cu32; cpu.push(v); }
  cpu.push(0x41f34f); f_0042d110(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41f353 => {
  { let v = 0x500a98u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41f35e); f_0041f130(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041f370(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41f370); }
 let mut pc: u32 = 0x41f370;
 loop { match pc {
 0x41f370 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = 0xc9ce28u32; cpu.esi = v; }
  pc = 0x41f379; continue;
 }
 0x41f379 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), 0x0u32); }
  if cpu.zf { pc = 0x41f38c; continue; }
  pc = 0x41f37e; continue;
 }
 0x41f37e => {
  { let v = 0x500a98u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x41f389); f_0041f090(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x41f38c; continue;
 }
 0x41f38c => {
  { let v: u32 = cpu.esi.wrapping_add(0xcu32); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.esi, 0xc9da28u32); }
  if (cpu.sf != cpu.of) { pc = 0x41f379; continue; }
  pc = 0x41f398; continue;
 }
 0x41f398 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041f3a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41f3a0); }
 let mut pc: u32 = 0x41f3a0;
 loop { match pc {
 0x41f3a0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x404u32); cpu.esp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x41f3ac); f_0042cb50(cpu);
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { cpu.sub32(cpu.ebp, 0x2u32); }
  if (cpu.sf == cpu.of) { pc = 0x41f3c8; continue; }
  pc = 0x41f3b3; continue;
 }
 0x41f3b3 => {
  { let v = 0x4e1ef4u32; cpu.push(v); }
  cpu.push(0x41f3bd); f_0042d110(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x404u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41f3c8 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x41f3cf); f_0042cb60(cpu);
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41f3d5); f_0041eef0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x41f3fe; continue; }
  pc = 0x41f3e1; continue;
 }
 0x41f3e1 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x41f3e8); f_0042cb60(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4e1e2cu32; cpu.push(v); }
  cpu.push(0x41f3f3); f_0042d110(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x404u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41f3fe => {
  { cpu.sub32(cpu.ebp, 0x2u32); }
  if !cpu.zf { pc = 0x41f44f; continue; }
  pc = 0x41f403; continue;
 }
 0x41f403 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xc9ce28u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x41f432; continue; }
  pc = 0x41f411; continue;
 }
 0x41f411 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x41f419); f_0042cb60(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4e1ee4u32; cpu.push(v); }
  cpu.push(0x41f427); f_0042d110(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x404u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41f432 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x41f439); f_0042cb60(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4e1ed0u32; cpu.push(v); }
  cpu.push(0x41f444); f_0042d110(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x404u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41f44f => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x2u32; cpu.ebx = v; }
  { cpu.sub32(cpu.ebp, cpu.ebx); }
  { let v: u8 = 0x0u8; cpu.w8(0xcu32.wrapping_add(cpu.esp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41f4d4; continue; }
  pc = 0x41f45e; continue;
 }
 0x41f45e => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x41f460; continue;
 }
 0x41f460 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x41f466); f_0042cb60(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edx = v; }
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
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  { cpu.movs(1, true); }
  if cpu.zf { pc = 0x41f4c9; continue; }
  pc = 0x41f49b; continue;
 }
 0x41f49b => {
  { let v: u32 = 0x4df728u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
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
  pc = 0x41f4c9; continue;
 }
 0x41f4c9 => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.ebp); }
  if (cpu.sf != cpu.of) { pc = 0x41f460; continue; }
  pc = 0x41f4ce; continue;
 }
 0x41f4ce => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x41f4d4; continue;
 }
 0x41f4d4 => {
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41f4df); f_0041f090(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x404u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041f4f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41f4f0); }
 let mut pc: u32 = 0x41f4f0;
 loop { match pc {
 0x41f4f0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x404u32); cpu.esp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x41f4fc); f_0042cb50(cpu);
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { cpu.sub32(cpu.ebp, 0x2u32); }
  if (cpu.sf == cpu.of) { pc = 0x41f518; continue; }
  pc = 0x41f503; continue;
 }
 0x41f503 => {
  { let v = 0x4e1f28u32; cpu.push(v); }
  cpu.push(0x41f50d); f_0042d110(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x404u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41f518 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x41f51f); f_0042cb60(cpu);
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41f525); f_0041eef0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x41f54e; continue; }
  pc = 0x41f531; continue;
 }
 0x41f531 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x41f538); f_0042cb60(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4e1e2cu32; cpu.push(v); }
  cpu.push(0x41f543); f_0042d110(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x404u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41f54e => {
  { cpu.sub32(cpu.ebp, 0x2u32); }
  if !cpu.zf { pc = 0x41f59f; continue; }
  pc = 0x41f553; continue;
 }
 0x41f553 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xc9da28u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x41f582; continue; }
  pc = 0x41f561; continue;
 }
 0x41f561 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x41f569); f_0042cb60(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4e1ee4u32; cpu.push(v); }
  cpu.push(0x41f577); f_0042d110(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x404u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41f582 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x41f589); f_0042cb60(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4e1ed0u32; cpu.push(v); }
  cpu.push(0x41f594); f_0042d110(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x404u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41f59f => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x2u32; cpu.ebx = v; }
  { cpu.sub32(cpu.ebp, cpu.ebx); }
  { let v: u8 = 0x0u8; cpu.w8(0xcu32.wrapping_add(cpu.esp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41f624; continue; }
  pc = 0x41f5ae; continue;
 }
 0x41f5ae => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x41f5b0; continue;
 }
 0x41f5b0 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x41f5b6); f_0042cb60(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edx = v; }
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
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  { cpu.movs(1, true); }
  if cpu.zf { pc = 0x41f619; continue; }
  pc = 0x41f5eb; continue;
 }
 0x41f5eb => {
  { let v: u32 = 0x4df728u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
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
  pc = 0x41f619; continue;
 }
 0x41f619 => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.ebp); }
  if (cpu.sf != cpu.of) { pc = 0x41f5b0; continue; }
  pc = 0x41f61e; continue;
 }
 0x41f61e => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x41f624; continue;
 }
 0x41f624 => {
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41f62f); f_0041f0e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x404u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041f640(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41f640); }
 let mut pc: u32 = 0x41f640;
 loop { match pc {
 0x41f640 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x404u32); cpu.esp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x41f64c); f_0042cb50(cpu);
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { cpu.sub32(cpu.ebp, 0x2u32); }
  if (cpu.sf == cpu.of) { pc = 0x41f668; continue; }
  pc = 0x41f653; continue;
 }
 0x41f653 => {
  { let v = 0x4e1f60u32; cpu.push(v); }
  cpu.push(0x41f65d); f_0042d110(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x404u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41f668 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x41f66f); f_0042cb60(cpu);
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41f675); f_0041eef0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x41f69e; continue; }
  pc = 0x41f681; continue;
 }
 0x41f681 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x41f688); f_0042cb60(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4e1e2cu32; cpu.push(v); }
  cpu.push(0x41f693); f_0042d110(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x404u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41f69e => {
  { cpu.sub32(cpu.ebp, 0x2u32); }
  if !cpu.zf { pc = 0x41f6ef; continue; }
  pc = 0x41f6a3; continue;
 }
 0x41f6a3 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xc9e648u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x41f6d2; continue; }
  pc = 0x41f6b1; continue;
 }
 0x41f6b1 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x41f6b9); f_0042cb60(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4e1ee4u32; cpu.push(v); }
  cpu.push(0x41f6c7); f_0042d110(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x404u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41f6d2 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x41f6d9); f_0042cb60(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4e1ed0u32; cpu.push(v); }
  cpu.push(0x41f6e4); f_0042d110(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x404u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x41f6ef => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x2u32; cpu.ebx = v; }
  { cpu.sub32(cpu.ebp, cpu.ebx); }
  { let v: u8 = 0x0u8; cpu.w8(0xcu32.wrapping_add(cpu.esp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41f774; continue; }
  pc = 0x41f6fe; continue;
 }
 0x41f6fe => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x41f700; continue;
 }
 0x41f700 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x41f706); f_0042cb60(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edx = v; }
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
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  { cpu.movs(1, true); }
  if cpu.zf { pc = 0x41f769; continue; }
  pc = 0x41f73b; continue;
 }
 0x41f73b => {
  { let v: u32 = 0x4df728u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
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
  pc = 0x41f769; continue;
 }
 0x41f769 => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.ebp); }
  if (cpu.sf != cpu.of) { pc = 0x41f700; continue; }
  pc = 0x41f76e; continue;
 }
 0x41f76e => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x41f774; continue;
 }
 0x41f774 => {
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41f77f); f_0041f130(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x404u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041f790(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41f790); }
 let mut pc: u32 = 0x41f790;
 loop { match pc {
 0x41f790 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x4e1fd0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x41f7a2); f_00430bc0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x41f7a9; continue;
 }
 0x41f7a9 => {
  { let v: u32 = cpu.r32(0xc9ce28u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x41f7d1; continue; }
  pc = 0x41f7b3; continue;
 }
 0x41f7b3 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); }
  if cpu.zf { pc = 0x41f7d1; continue; }
  pc = 0x41f7b8; continue;
 }
 0x41f7b8 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x41f7bf); f_0041efd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4e1fc0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x41f7ce); f_00430bc0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x41f7d1; continue;
 }
 0x41f7d1 => {
  { let v: u32 = cpu.r32(0xc9da28u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x41f7f9; continue; }
  pc = 0x41f7db; continue;
 }
 0x41f7db => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); }
  if cpu.zf { pc = 0x41f7f9; continue; }
  pc = 0x41f7e0; continue;
 }
 0x41f7e0 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x41f7e7); f_0041efd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4e1facu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x41f7f6); f_00430bc0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x41f7f9; continue;
 }
 0x41f7f9 => {
  { let v: u32 = cpu.r32(0xc9e648u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x41f821; continue; }
  pc = 0x41f803; continue;
 }
 0x41f803 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); }
  if cpu.zf { pc = 0x41f821; continue; }
  pc = 0x41f808; continue;
 }
 0x41f808 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x41f80f); f_0041efd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4e1f98u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x41f81e); f_00430bc0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x41f821; continue;
 }
 0x41f821 => {
  { let v: u32 = cpu.edi.wrapping_add(0xcu32); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.edi, 0xc00u32); }
  if (cpu.sf != cpu.of) { pc = 0x41f7a9; continue; }
  pc = 0x41f831; continue;
 }
 0x41f831 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0041f840(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x41f840); }
 let mut pc: u32 = 0x41f840;
 loop { match pc {
 0x41f840 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = 0xc9ce28u32; cpu.esi = v; }
  pc = 0x41f849; continue;
 }
 0x41f849 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x41f86c; continue; }
  pc = 0x41f84f; continue;
 }
 0x41f84f => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); }
  if cpu.zf { pc = 0x41f86c; continue; }
  pc = 0x41f854; continue;
 }
 0x41f854 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x41f85b); f_0041efd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4e1fdcu32; cpu.push(v); }
  cpu.push(0x41f869); f_0042d110(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x41f86c; continue;
 }
 0x41f86c => {
  { let v: u32 = cpu.esi.wrapping_add(0xcu32); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.esi, 0xc9da28u32); }
  if (cpu.sf != cpu.of) { pc = 0x41f849; continue; }
  pc = 0x41f878; continue;
 }
 0x41f878 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
