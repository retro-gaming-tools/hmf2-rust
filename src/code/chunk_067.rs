#![allow(warnings)]
use recomp_runtime::Cpu;
use super::*;

pub fn f_1203add0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203add0); }
 let mut pc: u32 = 0x1203add0;
 loop { match pc {
 0x1203add0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.and32(cpu.ecx, 0x3u32); }
  if cpu.zf { pc = 0x1203adec; continue; }
  pc = 0x1203addd; continue;
 }
 0x1203addd => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x1203ae1f; continue; }
  pc = 0x1203ade4; continue;
 }
 0x1203ade4 => {
  { cpu.and32(cpu.ecx, 0x3u32); }
  if !cpu.zf { pc = 0x1203addd; continue; }
  pc = 0x1203adec; continue;
 }
 0x1203adec => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = 0x7efefeffu32; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax ^ cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { cpu.and32(cpu.eax, 0x81010100u32); }
  if cpu.zf { pc = 0x1203adec; continue; }
  pc = 0x1203ae04; continue;
 }
 0x1203ae04 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x1203ae2e; continue; }
  pc = 0x1203ae0b; continue;
 }
 0x1203ae0b => {
  { cpu.and8(((cpu.eax >> 8) as u8), ((cpu.eax >> 8) as u8)); }
  if cpu.zf { pc = 0x1203ae29; continue; }
  pc = 0x1203ae0f; continue;
 }
 0x1203ae0f => {
  { cpu.and32(cpu.eax, 0xff0000u32); }
  if cpu.zf { pc = 0x1203ae24; continue; }
  pc = 0x1203ae16; continue;
 }
 0x1203ae16 => {
  { cpu.and32(cpu.eax, 0xff000000u32); }
  if cpu.zf { pc = 0x1203ae1f; continue; }
  pc = 0x1203ae1d; continue;
 }
 0x1203ae1d => {
  pc = 0x1203adec; continue;
 }
 0x1203ae1f => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.ecx); cpu.edi = v; }
  pc = 0x1203ae31; continue;
 }
 0x1203ae24 => {
  { let v: u32 = 0xfffffffeu32.wrapping_add(cpu.ecx); cpu.edi = v; }
  pc = 0x1203ae31; continue;
 }
 0x1203ae29 => {
  { let v: u32 = 0xfffffffdu32.wrapping_add(cpu.ecx); cpu.edi = v; }
  pc = 0x1203ae31; continue;
 }
 0x1203ae2e => {
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ecx); cpu.edi = v; }
  pc = 0x1203ae31; continue;
 }
 0x1203ae31 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, 0x3u32); }
  if cpu.zf { pc = 0x1203ae56; continue; }
  pc = 0x1203ae3d; continue;
 }
 0x1203ae3d => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x1203aea8; continue; }
  pc = 0x1203ae44; continue;
 }
 0x1203ae44 => {
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.and32(cpu.ecx, 0x3u32); }
  if !cpu.zf { pc = 0x1203ae3d; continue; }
  pc = 0x1203ae4f; continue;
 }
 0x1203ae4f => {
  pc = 0x1203ae56; continue;
 }
 0x1203ae51 => {
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  pc = 0x1203ae56; continue;
 }
 0x1203ae56 => {
  { let v: u32 = 0x7efefeffu32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax ^ cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { cpu.and32(cpu.eax, 0x81010100u32); }
  if cpu.zf { pc = 0x1203ae51; continue; }
  pc = 0x1203ae70; continue;
 }
 0x1203ae70 => {
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x1203aea8; continue; }
  pc = 0x1203ae74; continue;
 }
 0x1203ae74 => {
  { cpu.and8(((cpu.edx >> 8) as u8), ((cpu.edx >> 8) as u8)); }
  if cpu.zf { pc = 0x1203ae9f; continue; }
  pc = 0x1203ae78; continue;
 }
 0x1203ae78 => {
  { cpu.and32(cpu.edx, 0xff0000u32); }
  if cpu.zf { pc = 0x1203ae92; continue; }
  pc = 0x1203ae80; continue;
 }
 0x1203ae80 => {
  { cpu.and32(cpu.edx, 0xff000000u32); }
  if cpu.zf { pc = 0x1203ae8a; continue; }
  pc = 0x1203ae88; continue;
 }
 0x1203ae88 => {
  pc = 0x1203ae51; continue;
 }
 0x1203ae8a => {
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203ae92 => {
  { let v: u16 = (cpu.edx as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203ae9f => {
  { let v: u16 = (cpu.edx as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203aea8 => {
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203aeb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203aeb0); }
 let mut pc: u32 = 0x1203aeb0;
 loop { match pc {
 0x1203aeb0 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x1203af03; continue; }
  pc = 0x1203aebc; continue;
 }
 0x1203aebc => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.esp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { cpu.sub32(cpu.edx, 0x4u32); }
  if cpu.cf { pc = 0x1203aef7; continue; }
  pc = 0x1203aeca; continue;
 }
 0x1203aeca => {
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x1203aed9; continue; }
  pc = 0x1203aed1; continue;
 }
 0x1203aed1 => {
  { let v: u32 = cpu.edx.wrapping_sub(cpu.ecx); cpu.edx = v; }
  pc = 0x1203aed3; continue;
 }
 0x1203aed3 => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { pc = 0x1203aed3; continue; }
  pc = 0x1203aed9; continue;
 }
 0x1203aed9 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 8u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.edx & 0x3u32; cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x1203aef7; continue; }
  pc = 0x1203aef1; continue;
 }
 0x1203aef1 => {
  { cpu.stos(4, true); }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x1203aefd; continue; }
  pc = 0x1203aef7; continue;
 }
 0x1203aef7 => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  if !cpu.zf { pc = 0x1203aef7; continue; }
  pc = 0x1203aefd; continue;
 }
 0x1203aefd => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203af03 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203af10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203af10); }
 let mut pc: u32 = 0x1203af10;
 loop { match pc {
 0x1203af10 => {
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
  if (cpu.cf || cpu.zf) { pc = 0x1203af30; continue; }
  pc = 0x1203af28; continue;
 }
 0x1203af28 => {
  { cpu.sub32(cpu.edi, cpu.eax); }
  if cpu.cf { pc = 0x1203b0a8; continue; }
  pc = 0x1203af30; continue;
 }
 0x1203af30 => {
  { cpu.and32(cpu.edi, 0x3u32); }
  if !cpu.zf { pc = 0x1203af4c; continue; }
  pc = 0x1203af38; continue;
 }
 0x1203af38 => {
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx & 0x3u32; cpu.edx = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x1203af6c; continue; }
  pc = 0x1203af43; continue;
 }
 0x1203af43 => {
  { cpu.movs(4, true); }
  pc = cpu.r32(0x1203b058u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x1203af4c => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = 0x3u32; cpu.edx = v; }
  { let v: u32 = cpu.sub32(cpu.ecx, 0x4u32); cpu.ecx = v; }
  if cpu.cf { pc = 0x1203af64; continue; }
  pc = 0x1203af58; continue;
 }
 0x1203af58 => {
  { let v: u32 = cpu.eax & 0x3u32; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.eax); cpu.ecx = v; }
  pc = cpu.r32(0x1203af70u32.wrapping_add(cpu.eax.wrapping_mul(4))); continue;
 }
 0x1203af64 => {
  pc = cpu.r32(0x1203b068u32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x1203af6c => {
  pc = cpu.r32(0x1203afecu32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x1203af80 => {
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
  if cpu.cf { pc = 0x1203af6c; continue; }
  pc = 0x1203afa0; continue;
 }
 0x1203afa0 => {
  { cpu.movs(4, true); }
  pc = cpu.r32(0x1203b058u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x1203afac => {
  { let v: u32 = cpu.edx & cpu.ecx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x2u32); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x1203af6c; continue; }
  pc = 0x1203afc6; continue;
 }
 0x1203afc6 => {
  { cpu.movs(4, true); }
  pc = cpu.r32(0x1203b058u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x1203afd0 => {
  { let v: u32 = cpu.edx & cpu.ecx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x1203af6c; continue; }
  pc = 0x1203afe0; continue;
 }
 0x1203afe0 => {
  { cpu.movs(4, true); }
  pc = cpu.r32(0x1203b058u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x1203b00c => {
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe4u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1203b014; continue;
 }
 0x1203b014 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1203b01c; continue;
 }
 0x1203b01c => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1203b024; continue;
 }
 0x1203b024 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1203b02c; continue;
 }
 0x1203b02c => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1203b034; continue;
 }
 0x1203b034 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1203b03c; continue;
 }
 0x1203b03c => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.edi, cpu.eax); cpu.edi = v; }
  pc = 0x1203b04f; continue;
 }
 0x1203b04f => {
  pc = cpu.r32(0x1203b058u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x1203b068 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203b070 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203b07c => {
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
 0x1203b090 => {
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
 0x1203b0a8 => {
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.esi = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.edi.wrapping_mul(1)); cpu.edi = v; }
  { cpu.and32(cpu.edi, 0x3u32); }
  if !cpu.zf { pc = 0x1203b0dc; continue; }
  pc = 0x1203b0b8; continue;
 }
 0x1203b0b8 => {
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx & 0x3u32; cpu.edx = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x1203b0d0; continue; }
  pc = 0x1203b0c3; continue;
 }
 0x1203b0c3 => {
  { cpu.df = true; }
  { cpu.movs(4, true); }
  { cpu.df = false; }
  pc = cpu.r32(0x1203b1f0u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x1203b0d0 => {
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  pc = cpu.r32(0x1203b1a0u32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x1203b0dc => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = 0x3u32; cpu.edx = v; }
  { cpu.sub32(cpu.ecx, 0x4u32); }
  if cpu.cf { pc = 0x1203b0f4; continue; }
  pc = 0x1203b0e8; continue;
 }
 0x1203b0e8 => {
  { let v: u32 = cpu.eax & 0x3u32; cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.ecx, cpu.eax); cpu.ecx = v; }
  pc = cpu.r32(0x1203b0f8u32.wrapping_add(cpu.eax.wrapping_mul(4))); continue;
 }
 0x1203b0f4 => {
  pc = cpu.r32(0x1203b1f0u32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x1203b108 => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & cpu.ecx; cpu.edx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x1203b0d0; continue; }
  pc = 0x1203b11a; continue;
 }
 0x1203b11a => {
  { cpu.df = true; }
  { cpu.movs(4, true); }
  { cpu.df = false; }
  pc = cpu.r32(0x1203b1f0u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x1203b128 => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & cpu.ecx; cpu.edx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.esi.wrapping_sub(0x2u32); cpu.esi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(0x2u32); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x1203b0d0; continue; }
  pc = 0x1203b144; continue;
 }
 0x1203b144 => {
  { cpu.df = true; }
  { cpu.movs(4, true); }
  { cpu.df = false; }
  pc = cpu.r32(0x1203b1f0u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x1203b150 => {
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
  if cpu.cf { pc = 0x1203b0d0; continue; }
  pc = 0x1203b176; continue;
 }
 0x1203b176 => {
  { cpu.df = true; }
  { cpu.movs(4, true); }
  { cpu.df = false; }
  pc = cpu.r32(0x1203b1f0u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x1203b1a4 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1203b1ac; continue;
 }
 0x1203b1ac => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1203b1b4; continue;
 }
 0x1203b1b4 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1203b1bc; continue;
 }
 0x1203b1bc => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1203b1c4; continue;
 }
 0x1203b1c4 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1203b1cc; continue;
 }
 0x1203b1cc => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1203b1d4; continue;
 }
 0x1203b1d4 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.edi, cpu.eax); cpu.edi = v; }
  pc = 0x1203b1e7; continue;
 }
 0x1203b1e7 => {
  pc = cpu.r32(0x1203b1f0u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x1203b200 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203b208 => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203b218 => {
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
 0x1203b22c => {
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
pub fn f_1203af70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203af70); }
 let mut pc: u32 = 0x1203af70;
 loop { match pc {
 0x1203af6c => {
  pc = cpu.r32(0x1203afecu32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x1203af70 => {
  { cpu.scas(4, 0); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.edx = v; }
  {  }
  { let v: u8 = cpu.sub8(cpu.r8(0xafac1203u32.wrapping_add(cpu.edi)), 0x3u8); cpu.w8(0xafac1203u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.adc8((cpu.edx as u8), (cpu.eax as u8)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.scas(4, 0); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.edx = v; }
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
  if cpu.cf { pc = 0x1203af6c; continue; }
  pc = 0x1203afa0; continue;
 }
 0x1203afa0 => {
  { cpu.movs(4, true); }
  pc = cpu.r32(0x1203b058u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x1203b00c => {
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe4u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1203b014; continue;
 }
 0x1203b014 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1203b01c; continue;
 }
 0x1203b01c => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1203b024; continue;
 }
 0x1203b024 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1203b02c; continue;
 }
 0x1203b02c => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1203b034; continue;
 }
 0x1203b034 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1203b03c; continue;
 }
 0x1203b03c => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.edi, cpu.eax); cpu.edi = v; }
  pc = 0x1203b04f; continue;
 }
 0x1203b04f => {
  pc = cpu.r32(0x1203b058u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x1203b068 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203b070 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203b07c => {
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
 0x1203b090 => {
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
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203afec(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203afec); }
 let mut pc: u32 = 0x1203afec;
 loop { match pc {
 0x1203afec => {
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u8 = 0x3u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.adc8(((cpu.ebx >> 8) as u8), cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4)))); cpu.ebx = (cpu.ebx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.edx = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0xb0u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.edx = v; }
  { let v: u8 = (cpu.eax as u8).wrapping_sub(0xb0u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.edx = v; }
  { let v: u8 = (cpu.eax as u8) & 0xb0u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.add32(cpu.edx, cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.edx = v; }
  { let v: u8 = cpu.sbb8((cpu.eax as u8), 0xb0u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.add32(cpu.edx, cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.edx = v; }
  { let v: u8 = cpu.adc8((cpu.eax as u8), 0xb0u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.edx = v; }
  { let v: u8 = (cpu.eax as u8) | 0xb0u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe4u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.edi, cpu.eax); cpu.edi = v; }
  pc = cpu.r32(0x1203b058u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x1203b068 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203b070 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203b07c => {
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
 0x1203b090 => {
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
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203b058(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203b058); }
 let mut pc: u32 = 0x1203b058;
 loop { match pc {
 0x1203b058 => {
  { let v = 0x701203b0u32; cpu.push(v); }
  { let v: u8 = 0x3u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.adc8(((cpu.ebx >> 8) as u8), cpu.r8(0x3u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4)))); cpu.ebx = (cpu.ebx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = cpu.adc8((cpu.edx as u8), cpu.r8(0x8b1203b0u32.wrapping_add(cpu.eax))); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u8 = cpu.or8(cpu.r8(0x5fu32.wrapping_add(cpu.esi)), (cpu.ebx as u8)); cpu.w8(0x5fu32.wrapping_add(cpu.esi), v); }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203b0f8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203b0f8); }
 let mut pc: u32 = 0x1203b0f8;
 loop { match pc {
 0x1203b0d0 => {
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  pc = cpu.r32(0x1203b1a0u32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x1203b0f8 => {
  { let v: u8 = 0x3u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.adc8((cpu.edx as u8), cpu.r8(0x1203b108u32.wrapping_add(cpu.eax))); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0xb1501203u32.wrapping_add(cpu.ecx)).wrapping_sub(((cpu.edx >> 8) as u8)); cpu.w8(0xb1501203u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & cpu.ecx; cpu.edx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x1203b0d0; continue; }
  pc = 0x1203b11a; continue;
 }
 0x1203b11a => {
  { cpu.df = true; }
  { cpu.movs(4, true); }
  { cpu.df = false; }
  pc = cpu.r32(0x1203b1f0u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x1203b1a4 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1203b1ac; continue;
 }
 0x1203b1ac => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1203b1b4; continue;
 }
 0x1203b1b4 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1203b1bc; continue;
 }
 0x1203b1bc => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1203b1c4; continue;
 }
 0x1203b1c4 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1203b1cc; continue;
 }
 0x1203b1cc => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1203b1d4; continue;
 }
 0x1203b1d4 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.edi, cpu.eax); cpu.edi = v; }
  pc = 0x1203b1e7; continue;
 }
 0x1203b1e7 => {
  pc = cpu.r32(0x1203b1f0u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x1203b200 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203b208 => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203b218 => {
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
 0x1203b22c => {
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
pub fn f_1203b1a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203b1a0); }
 let mut pc: u32 = 0x1203b1a0;
 loop { match pc {
 0x1203b1a0 => {
  cpu.unimplemented(0x1203b1a0, "Out");
  { let v: u32 = cpu.edx.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.edi, cpu.eax); cpu.edi = v; }
  pc = cpu.r32(0x1203b1f0u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x1203b200 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203b208 => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203b218 => {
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
 0x1203b22c => {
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
pub fn f_1203b1f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203b1f0); }
 let mut pc: u32 = 0x1203b1f0;
 loop { match pc {
 0x1203b1f0 => {
  { let v: u8 = cpu.r8(0xb2081203u32.wrapping_add(cpu.edx)).wrapping_add(((cpu.edx >> 8) as u8)); cpu.w8(0xb2081203u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.add32(cpu.edx, cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.edx = v; }
  { let v: u8 = cpu.sbb8(cpu.r8(0xb22c1203u32.wrapping_add(cpu.edx)), ((cpu.edx >> 8) as u8)); cpu.w8(0xb22c1203u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.add32(cpu.edx, cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203b245(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203b245); }
 let mut pc: u32 = 0x1203b245;
 loop { match pc {
 0x1203b245 => {
  { let v = 0x2u32; cpu.push(v); }
  cpu.push(0x1203b24c); f_12035850(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203b24e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203b24e); }
 let mut pc: u32 = 0x1203b24e;
 loop { match pc {
 0x1203b24e => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  let t = cpu.r32(0x120410bcu32); cpu.push(0x1203b260); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1203b266; continue; }
  pc = 0x1203b264; continue;
 }
 0x1203b264 => {
  { let v: u32 = cpu.xor32(cpu.esi, cpu.esi); cpu.esi = v; }
  pc = 0x1203b266; continue;
 }
 0x1203b266 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203b26a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203b26a); }
 let mut pc: u32 = 0x1203b26a;
 loop { match pc {
 0x1203b26a => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  let t = cpu.r32(0x12041000u32); cpu.push(0x1203b27c); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1203b282; continue; }
  pc = 0x1203b280; continue;
 }
 0x1203b280 => {
  { let v: u32 = cpu.xor32(cpu.esi, cpu.esi); cpu.esi = v; }
  pc = 0x1203b282; continue;
 }
 0x1203b282 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203b286(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203b286); }
 let mut pc: u32 = 0x1203b286;
 loop { match pc {
 0x1203b286 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.push(v); }
  let t = cpu.r32(0x120410c0u32); cpu.push(0x1203b294); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1203b29a; continue; }
  pc = 0x1203b298; continue;
 }
 0x1203b298 => {
  { let v: u32 = cpu.xor32(cpu.esi, cpu.esi); cpu.esi = v; }
  pc = 0x1203b29a; continue;
 }
 0x1203b29a => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203b29e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203b29e); }
 let mut pc: u32 = 0x1203b29e;
 loop { match pc {
 0x1203b29e => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.imul2_32(cpu.esi, cpu.r32(0x14u32.wrapping_add(cpu.esp))); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0xffffffe0u32); }
  { let v: u32 = cpu.esi; cpu.ebx = v; }
  if (!cpu.cf && !cpu.zf) { pc = 0x1203b2be; continue; }
  pc = 0x1203b2b1; continue;
 }
 0x1203b2b1 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x1203b2b8; continue; }
  pc = 0x1203b2b5; continue;
 }
 0x1203b2b5 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x1203b2b8; continue;
 }
 0x1203b2b8 => {
  { let v: u32 = cpu.esi.wrapping_add(0xfu32); cpu.esi = v; }
  { let v: u32 = cpu.esi & 0xfffffff0u32; cpu.esi = v; }
  pc = 0x1203b2be; continue;
 }
 0x1203b2be => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.esi, 0xffffffe0u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1203b2ff; continue; }
  pc = 0x1203b2c5; continue;
 }
 0x1203b2c5 => {
  { cpu.sub32(cpu.ebx, cpu.r32(0x1204b3f0u32)); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1203b2ea; continue; }
  pc = 0x1203b2cd; continue;
 }
 0x1203b2cd => {
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x1203b2d4); f_12038114(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1203b2da); f_1203975c(cpu);
  { let v = 0x9u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  cpu.push(0x1203b2e3); f_12038175(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x1203b315; continue; }
  pc = 0x1203b2ea; continue;
 }
 0x1203b2ea => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x8u32; cpu.push(v); }
  { let v = cpu.r32(0x12350afcu32); cpu.push(v); }
  let t = cpu.r32(0x12041010u32); cpu.push(0x1203b2f9); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x1203b321; continue; }
  pc = 0x1203b2ff; continue;
 }
 0x1203b2ff => {
  { cpu.sub32(cpu.r32(0x1219e7f8u32), 0x0u32); }
  if cpu.zf { pc = 0x1203b321; continue; }
  pc = 0x1203b308; continue;
 }
 0x1203b308 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1203b30e); f_120392fc(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x1203b327; continue; }
  pc = 0x1203b313; continue;
 }
 0x1203b313 => {
  pc = 0x1203b2be; continue;
 }
 0x1203b315 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1203b31e); f_1203aeb0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x1203b321; continue;
 }
 0x1203b321 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x1203b323; continue;
 }
 0x1203b323 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203b327 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1203b323; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203b350(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203b350); }
 let mut pc: u32 = 0x1203b350;
 loop { match pc {
 0x1203b350 => {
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
  if (cpu.cf || cpu.zf) { pc = 0x1203b370; continue; }
  pc = 0x1203b368; continue;
 }
 0x1203b368 => {
  { cpu.sub32(cpu.edi, cpu.eax); }
  if cpu.cf { pc = 0x1203b4e8; continue; }
  pc = 0x1203b370; continue;
 }
 0x1203b370 => {
  { cpu.and32(cpu.edi, 0x3u32); }
  if !cpu.zf { pc = 0x1203b38c; continue; }
  pc = 0x1203b378; continue;
 }
 0x1203b378 => {
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx & 0x3u32; cpu.edx = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x1203b3ac; continue; }
  pc = 0x1203b383; continue;
 }
 0x1203b383 => {
  { cpu.movs(4, true); }
  pc = cpu.r32(0x1203b498u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x1203b38c => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = 0x3u32; cpu.edx = v; }
  { let v: u32 = cpu.sub32(cpu.ecx, 0x4u32); cpu.ecx = v; }
  if cpu.cf { pc = 0x1203b3a4; continue; }
  pc = 0x1203b398; continue;
 }
 0x1203b398 => {
  { let v: u32 = cpu.eax & 0x3u32; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.eax); cpu.ecx = v; }
  pc = cpu.r32(0x1203b3b0u32.wrapping_add(cpu.eax.wrapping_mul(4))); continue;
 }
 0x1203b3a4 => {
  pc = cpu.r32(0x1203b4a8u32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x1203b3ac => {
  pc = cpu.r32(0x1203b42cu32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x1203b3c0 => {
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
  if cpu.cf { pc = 0x1203b3ac; continue; }
  pc = 0x1203b3e0; continue;
 }
 0x1203b3e0 => {
  { cpu.movs(4, true); }
  pc = cpu.r32(0x1203b498u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x1203b3ec => {
  { let v: u32 = cpu.edx & cpu.ecx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x2u32); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x1203b3ac; continue; }
  pc = 0x1203b406; continue;
 }
 0x1203b406 => {
  { cpu.movs(4, true); }
  pc = cpu.r32(0x1203b498u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x1203b410 => {
  { let v: u32 = cpu.edx & cpu.ecx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x1203b3ac; continue; }
  pc = 0x1203b420; continue;
 }
 0x1203b420 => {
  { cpu.movs(4, true); }
  pc = cpu.r32(0x1203b498u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x1203b44c => {
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe4u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1203b454; continue;
 }
 0x1203b454 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1203b45c; continue;
 }
 0x1203b45c => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1203b464; continue;
 }
 0x1203b464 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1203b46c; continue;
 }
 0x1203b46c => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1203b474; continue;
 }
 0x1203b474 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1203b47c; continue;
 }
 0x1203b47c => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.edi, cpu.eax); cpu.edi = v; }
  pc = 0x1203b48f; continue;
 }
 0x1203b48f => {
  pc = cpu.r32(0x1203b498u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x1203b4a8 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203b4b0 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203b4bc => {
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
 0x1203b4d0 => {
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
 0x1203b4e8 => {
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.esi = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.edi.wrapping_mul(1)); cpu.edi = v; }
  { cpu.and32(cpu.edi, 0x3u32); }
  if !cpu.zf { pc = 0x1203b51c; continue; }
  pc = 0x1203b4f8; continue;
 }
 0x1203b4f8 => {
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx & 0x3u32; cpu.edx = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x1203b510; continue; }
  pc = 0x1203b503; continue;
 }
 0x1203b503 => {
  { cpu.df = true; }
  { cpu.movs(4, true); }
  { cpu.df = false; }
  pc = cpu.r32(0x1203b630u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x1203b510 => {
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  pc = cpu.r32(0x1203b5e0u32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x1203b51c => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = 0x3u32; cpu.edx = v; }
  { cpu.sub32(cpu.ecx, 0x4u32); }
  if cpu.cf { pc = 0x1203b534; continue; }
  pc = 0x1203b528; continue;
 }
 0x1203b528 => {
  { let v: u32 = cpu.eax & 0x3u32; cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.ecx, cpu.eax); cpu.ecx = v; }
  pc = cpu.r32(0x1203b538u32.wrapping_add(cpu.eax.wrapping_mul(4))); continue;
 }
 0x1203b534 => {
  pc = cpu.r32(0x1203b630u32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x1203b548 => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & cpu.ecx; cpu.edx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x1203b510; continue; }
  pc = 0x1203b55a; continue;
 }
 0x1203b55a => {
  { cpu.df = true; }
  { cpu.movs(4, true); }
  { cpu.df = false; }
  pc = cpu.r32(0x1203b630u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x1203b568 => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & cpu.ecx; cpu.edx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.esi.wrapping_sub(0x2u32); cpu.esi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(0x2u32); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x1203b510; continue; }
  pc = 0x1203b584; continue;
 }
 0x1203b584 => {
  { cpu.df = true; }
  { cpu.movs(4, true); }
  { cpu.df = false; }
  pc = cpu.r32(0x1203b630u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x1203b590 => {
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
  if cpu.cf { pc = 0x1203b510; continue; }
  pc = 0x1203b5b6; continue;
 }
 0x1203b5b6 => {
  { cpu.df = true; }
  { cpu.movs(4, true); }
  { cpu.df = false; }
  pc = cpu.r32(0x1203b630u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x1203b5e4 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1203b5ec; continue;
 }
 0x1203b5ec => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1203b5f4; continue;
 }
 0x1203b5f4 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1203b5fc; continue;
 }
 0x1203b5fc => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1203b604; continue;
 }
 0x1203b604 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1203b60c; continue;
 }
 0x1203b60c => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1203b614; continue;
 }
 0x1203b614 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.edi, cpu.eax); cpu.edi = v; }
  pc = 0x1203b627; continue;
 }
 0x1203b627 => {
  pc = cpu.r32(0x1203b630u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x1203b640 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203b648 => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203b658 => {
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
 0x1203b66c => {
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
pub fn f_1203b3b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203b3b0); }
 let mut pc: u32 = 0x1203b3b0;
 loop { match pc {
 0x1203b3b0 => {
  { let v: u8 = 0x3u8; cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = cpu.adc8((cpu.edx as u8), cpu.r8(0x1203b3c0u32.wrapping_add(cpu.eax))); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  cpu.unimplemented(0x1203b3b8, "In");
  { let v: u8 = 0x3u8; cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.adc8((cpu.edx as u8), cpu.r8(0x0u32.wrapping_add(cpu.eax))); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = 0x3u8; cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = cpu.adc8(((cpu.eax >> 8) as u8), cpu.r8(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u32 = cpu.ror32(cpu.r32(0x8a078806u32.wrapping_add(cpu.edx)), 1u32); cpu.w32(0x8a078806u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x468a0147u32.wrapping_add(cpu.eax)).wrapping_add(cpu.ecx); cpu.w32(0x468a0147u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.add8((cpu.eax as u8), (cpu.ecx as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.call(0x144b3bd7); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203b498(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203b498); }
 let mut pc: u32 = 0x1203b498;
 loop { match pc {
 0x1203b498 => {
  { cpu.and8((cpu.eax as u8), 0xb4u8); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.edx = v; }
  { let v: u8 = 0xb4u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.add32(cpu.edx, cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.edx = v; }
  { let v: u32 = 0xd01203b4u32; cpu.esp = v; }
  { let v: u8 = 0x3u8; cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = cpu.adc8((cpu.ecx as u8), cpu.r8(0x5f5e0845u32.wrapping_add(cpu.ebx))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203b538(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203b538); }
 let mut pc: u32 = 0x1203b538;
 loop { match pc {
 0x1203b510 => {
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  pc = cpu.r32(0x1203b5e0u32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x1203b538 => {
  { let v: u8 = 0x3u8; cpu.edx = (cpu.edx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = cpu.adc8((cpu.edx as u8), cpu.r8(0x1203b548u32.wrapping_add(cpu.eax))); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v = 0x901203b5u32; cpu.push(v); }
  { let v: u8 = 0x3u8; cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = cpu.adc8((cpu.ecx as u8), cpu.r8(0xd1230346u32.wrapping_add(cpu.edx))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x1203b510; continue; }
  pc = 0x1203b55a; continue;
 }
 0x1203b55a => {
  { cpu.df = true; }
  { cpu.movs(4, true); }
  { cpu.df = false; }
  pc = cpu.r32(0x1203b630u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x1203b5e4 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1203b5ec; continue;
 }
 0x1203b5ec => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1203b5f4; continue;
 }
 0x1203b5f4 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1203b5fc; continue;
 }
 0x1203b5fc => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1203b604; continue;
 }
 0x1203b604 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1203b60c; continue;
 }
 0x1203b60c => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1203b614; continue;
 }
 0x1203b614 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.edi, cpu.eax); cpu.edi = v; }
  pc = 0x1203b627; continue;
 }
 0x1203b627 => {
  pc = cpu.r32(0x1203b630u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x1203b640 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203b648 => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203b658 => {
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
 0x1203b66c => {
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
pub fn f_1203b5e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203b5e0); }
 let mut pc: u32 = 0x1203b5e0;
 loop { match pc {
 0x1203b5e0 => {
  cpu.unimplemented(0x1203b5e0, "Daa");
  { let v: u8 = 0x3u8; cpu.edx = (cpu.edx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = cpu.adc8((cpu.ecx as u8), cpu.r8(0x891c8e44u32.wrapping_add(cpu.ebx))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  cpu.call(0x1203b5ea); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203b630(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203b630); }
 let mut pc: u32 = 0x1203b630;
 loop { match pc {
 0x1203b630 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = 0x3u8; cpu.edx = (cpu.edx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = cpu.adc8((cpu.ecx as u8), cpu.r8(0xffffffb6u32.wrapping_add(cpu.eax))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.add32(cpu.edx, cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u8 = 0x3u8; cpu.edx = (cpu.edx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = cpu.adc8(((cpu.ecx >> 8) as u8), cpu.r8(0x3u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(4)))); cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = cpu.adc8((cpu.ecx as u8), cpu.r8(0x5f5e0845u32.wrapping_add(cpu.ebx))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203b685(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203b685); }
 let mut pc: u32 = 0x1203b685;
 loop { match pc {
 0x1203b685 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.r32(0x12350ae0u32)); }
  if !cpu.cf { pc = 0x1203b6d2; continue; }
  pc = 0x1203b692; continue;
 }
 0x1203b692 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x123509e0u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4))), 0x1u8); }
  if cpu.zf { pc = 0x1203b6d2; continue; }
  pc = 0x1203b6ad; continue;
 }
 0x1203b6ad => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1203b6b4); f_1203c779(cpu);
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1203b6c2); f_1203b6ea(cpu);
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  cpu.push(0x1203b6ca); f_1203c7d8(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203b6d2 => {
  cpu.push(0x1203b6d7); f_1203c507(cpu);
  { let v: u32 = 0x9u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x1203b6e2); f_1203c510(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) & 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203b6ea(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203b6ea); }
 let mut pc: u32 = 0x1203b6ea;
 loop { match pc {
 0x1203b6ea => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1203b6f6); f_1203c737(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x1203b709; continue; }
  pc = 0x1203b6fc; continue;
 }
 0x1203b6fc => {
  cpu.push(0x1203b701); f_1203c507(cpu);
  { let v: u32 = 0x9u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1203b736; continue;
 }
 0x1203b709 => {
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x120410c4u32); cpu.push(0x1203b71a); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.sub32(cpu.edi, 0xffffffffu32); }
  if !cpu.zf { pc = 0x1203b729; continue; }
  pc = 0x1203b721; continue;
 }
 0x1203b721 => {
  let t = cpu.r32(0x12041040u32); cpu.push(0x1203b727); cpu.call(t);
  pc = 0x1203b72b; continue;
 }
 0x1203b729 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x1203b72b; continue;
 }
 0x1203b72b => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1203b73b; continue; }
  pc = 0x1203b72f; continue;
 }
 0x1203b72f => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203b735); f_1203c494(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1203b736; continue;
 }
 0x1203b736 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x1203b75a; continue;
 }
 0x1203b73b => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.esi & 0x1fu32; cpu.esi = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x123509e0u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { let v: u8 = cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4))), 0xfdu8); cpu.w8(0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x1203b75a; continue;
 }
 0x1203b75a => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203b75d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203b75d); }
 let mut pc: u32 = 0x1203b75d;
 loop { match pc {
 0x1203b75d => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.r32(0x12350ae0u32)); }
  if !cpu.cf { pc = 0x1203b7aa; continue; }
  pc = 0x1203b76a; continue;
 }
 0x1203b76a => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x123509e0u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4))), 0x1u8); }
  if cpu.zf { pc = 0x1203b7aa; continue; }
  pc = 0x1203b785; continue;
 }
 0x1203b785 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1203b78c); f_1203c779(cpu);
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1203b79a); f_1203b7c2(cpu);
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  cpu.push(0x1203b7a2); f_1203c7d8(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203b7aa => {
  cpu.push(0x1203b7af); f_1203c507(cpu);
  { let v: u32 = 0x9u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x1203b7ba); f_1203c510(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) & 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203b7c2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203b7c2); }
 let mut pc: u32 = 0x1203b7c2;
 loop { match pc {
 0x1203b7c2 => {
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
  if !cpu.zf { pc = 0x1203b7e2; continue; }
  pc = 0x1203b7db; continue;
 }
 0x1203b7db => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1203b948; continue;
 }
 0x1203b7e2 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 5u32); cpu.eax = v; }
  { let v: u32 = 0x123509e0u32.wrapping_add(cpu.eax.wrapping_mul(4)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 2u32); cpu.esi = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))), 0x20u8); }
  if cpu.zf { pc = 0x1203b812; continue; }
  pc = 0x1203b804; continue;
 }
 0x1203b804 => {
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1203b80f); f_1203b6ea(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1203b812; continue;
 }
 0x1203b812 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.eax)), 0x80u8); }
  if cpu.zf { pc = 0x1203b8e1; continue; }
  pc = 0x1203b820; continue;
 }
 0x1203b820 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), cpu.edi); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  if (cpu.cf || cpu.zf) { pc = 0x1203b91c; continue; }
  pc = 0x1203b832; continue;
 }
 0x1203b832 => {
  { let v: u32 = 0xfffffbecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  pc = 0x1203b838; continue;
 }
 0x1203b838 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x10u32.wrapping_add(cpu.ebp))); }
  if !cpu.cf { pc = 0x1203b86c; continue; }
  pc = 0x1203b843; continue;
 }
 0x1203b843 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), 0xau8); }
  if !cpu.zf { pc = 0x1203b857; continue; }
  pc = 0x1203b850; continue;
 }
 0x1203b850 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0xdu8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x1203b857; continue;
 }
 0x1203b857 => {
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = 0xfffffbecu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.edx); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x400u32); }
  if (cpu.sf != cpu.of) { pc = 0x1203b838; continue; }
  pc = 0x1203b86c; continue;
 }
 0x1203b86c => {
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
  let t = cpu.r32(0x120410b8u32); cpu.push(0x1203b88f); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1203b8d6; continue; }
  pc = 0x1203b893; continue;
 }
 0x1203b893 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)).wrapping_add(cpu.eax); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if (cpu.sf != cpu.of) { pc = 0x1203b8a8; continue; }
  pc = 0x1203b89d; continue;
 }
 0x1203b89d => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x10u32.wrapping_add(cpu.ebp))); }
  if cpu.cf { pc = 0x1203b832; continue; }
  pc = 0x1203b8a8; continue;
 }
 0x1203b8a8 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x1203b8aa; continue;
 }
 0x1203b8aa => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if !cpu.zf { pc = 0x1203b945; continue; }
  pc = 0x1203b8b5; continue;
 }
 0x1203b8b5 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), cpu.edi); }
  if cpu.zf { pc = 0x1203b91c; continue; }
  pc = 0x1203b8ba; continue;
 }
 0x1203b8ba => {
  { let v = 0x5u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), cpu.esi); }
  if !cpu.zf { pc = 0x1203b90e; continue; }
  pc = 0x1203b8c2; continue;
 }
 0x1203b8c2 => {
  cpu.push(0x1203b8c7); f_1203c507(cpu);
  { let v: u32 = 0x9u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x1203b8d2); f_1203c510(cpu);
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1203b917; continue;
 }
 0x1203b8d6 => {
  let t = cpu.r32(0x12041040u32); cpu.push(0x1203b8dc); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203b8a8; continue;
 }
 0x1203b8e1 => {
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(v); }
  let t = cpu.r32(0x120410b8u32); cpu.push(0x1203b8f4); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1203b903; continue; }
  pc = 0x1203b8f8; continue;
 }
 0x1203b8f8 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203b8aa; continue;
 }
 0x1203b903 => {
  let t = cpu.r32(0x12041040u32); cpu.push(0x1203b909); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203b8aa; continue;
 }
 0x1203b90e => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1203b916); f_1203c494(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1203b917; continue;
 }
 0x1203b917 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x1203b948; continue;
 }
 0x1203b91c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))), 0x40u8); }
  if cpu.zf { pc = 0x1203b931; continue; }
  pc = 0x1203b925; continue;
 }
 0x1203b925 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x1au8); }
  if cpu.zf { pc = 0x1203b7db; continue; }
  pc = 0x1203b931; continue;
 }
 0x1203b931 => {
  cpu.push(0x1203b936); f_1203c507(cpu);
  { let v: u32 = 0x1cu32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x1203b941); f_1203c510(cpu);
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1203b917; continue;
 }
 0x1203b945 => {
  { let v: u32 = cpu.sub32(cpu.eax, cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  pc = 0x1203b948; continue;
 }
 0x1203b948 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203b94d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203b94d); }
 let mut pc: u32 = 0x1203b94d;
 loop { match pc {
 0x1203b94d => {
  { let v: u32 = cpu.inc32(cpu.r32(0x1219e7bcu32)); cpu.w32(0x1219e7bcu32, v); }
  { let v = 0x1000u32; cpu.push(v); }
  cpu.push(0x1203b95d); f_12035606(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  if cpu.zf { pc = 0x1203b976; continue; }
  pc = 0x1203b969; continue;
 }
 0x1203b969 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)) | 0x8u32; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x1000u32; cpu.w32(0x18u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1203b987; continue;
 }
 0x1203b976 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)) | 0x4u32; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x2u32; cpu.w32(0x18u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1203b987; continue;
 }
 0x1203b987 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.r32(0x4u32.wrapping_add(cpu.ecx)), 0x0u32); cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203b991(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203b991); }
 let mut pc: u32 = 0x1203b991;
 loop { match pc {
 0x1203b991 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x12350ae0u32)); }
  if cpu.cf { pc = 0x1203b9a0; continue; }
  pc = 0x1203b99d; continue;
 }
 0x1203b99d => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203b9a0 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x123509e0u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.and32(cpu.eax, 0x40u32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203b9ba(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203b9ba); }
 let mut pc: u32 = 0x1203b9ba;
 loop { match pc {
 0x1203b9ba => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x12350b04u32; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x1204100cu32); cpu.push(0x1203b9cc); cpu.call(t);
  { let v: u32 = cpu.r32(0x12041008u32); cpu.edi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x12350b00u32), cpu.ebx); }
  if cpu.zf { pc = 0x1203b9ea; continue; }
  pc = 0x1203b9dc; continue;
 }
 0x1203b9dc => {
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x1203b9df); cpu.call(t);
  { let v = 0x13u32; cpu.push(v); }
  cpu.push(0x1203b9e6); f_12038114(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x1203b9ea; continue;
 }
 0x1203b9ea => {
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1203b9f5); f_1203ba13(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x1203ba08; continue; }
  pc = 0x1203b9fe; continue;
 }
 0x1203b9fe => {
  { let v = 0x13u32; cpu.push(v); }
  cpu.push(0x1203ba05); f_12038175(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1203ba0b; continue;
 }
 0x1203ba08 => {
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x1203ba0b); cpu.call(t);
  pc = 0x1203ba0b; continue;
 }
 0x1203ba0b => {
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
pub fn f_1203ba13(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203ba13); }
 let mut pc: u32 = 0x1203ba13;
 loop { match pc {
 0x1203ba13 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1203ba1f; continue; }
  pc = 0x1203ba1d; continue;
 }
 0x1203ba1d => {
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203ba1f => {
  { cpu.sub32(cpu.r32(0x1219e7dcu32), 0x0u32); }
  if !cpu.zf { pc = 0x1203ba3a; continue; }
  pc = 0x1203ba28; continue;
 }
 0x1203ba28 => {
  { let v: u16 = cpu.r16(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), 0xffu16); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1203ba6c; continue; }
  pc = 0x1203ba33; continue;
 }
 0x1203ba33 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203ba3a => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x1204aefcu32); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x220u32; cpu.push(v); }
  { let v = cpu.r32(0x1219e7ecu32); cpu.push(v); }
  let t = cpu.r32(0x12041070u32); cpu.push(0x1203ba62); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1203ba6c; continue; }
  pc = 0x1203ba66; continue;
 }
 0x1203ba66 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x1203ba7a; continue; }
  pc = 0x1203ba6c; continue;
 }
 0x1203ba6c => {
  cpu.push(0x1203ba71); f_1203c507(cpu);
  { let v: u32 = 0x2au32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x1203ba7a; continue;
 }
 0x1203ba7a => {
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203ba80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203ba80); }
 let mut pc: u32 = 0x1203ba80;
 loop { match pc {
 0x1203ba80 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x1203baa2; continue; }
  pc = 0x1203ba8a; continue;
 }
 0x1203ba8a => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v = cpu.ecx; cpu.div32(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.div32(v); }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  pc = 0x1203bae3; continue;
 }
 0x1203baa2 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  pc = 0x1203bab0; continue;
 }
 0x1203bab0 => {
  { let v: u32 = cpu.shr32(cpu.ecx, 1u32); cpu.ecx = v; }
  { let v: u32 = cpu.rcr32(cpu.ebx, 1u32); cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.edx, 1u32); cpu.edx = v; }
  { let v: u32 = cpu.rcr32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.ecx, cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { pc = 0x1203bab0; continue; }
  pc = 0x1203babc; continue;
 }
 0x1203babc => {
  { let v = cpu.ebx; cpu.div32(v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.mul32(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.mul32(v); }
  { let v: u32 = cpu.add32(cpu.edx, cpu.ecx); cpu.edx = v; }
  if cpu.cf { pc = 0x1203bade; continue; }
  pc = 0x1203bad0; continue;
 }
 0x1203bad0 => {
  { cpu.sub32(cpu.edx, cpu.r32(0x10u32.wrapping_add(cpu.esp))); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1203bade; continue; }
  pc = 0x1203bad6; continue;
 }
 0x1203bad6 => {
  if cpu.cf { pc = 0x1203badf; continue; }
  pc = 0x1203bad8; continue;
 }
 0x1203bad8 => {
  { cpu.sub32(cpu.eax, cpu.r32(0xcu32.wrapping_add(cpu.esp))); }
  if (cpu.cf || cpu.zf) { pc = 0x1203badf; continue; }
  pc = 0x1203bade; continue;
 }
 0x1203bade => {
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  pc = 0x1203badf; continue;
 }
 0x1203badf => {
  { let v: u32 = cpu.xor32(cpu.edx, cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x1203bae3; continue;
 }
 0x1203bae3 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203baf0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203baf0); }
 let mut pc: u32 = 0x1203baf0;
 loop { match pc {
 0x1203baf0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x1203bb11; continue; }
  pc = 0x1203baf9; continue;
 }
 0x1203baf9 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v = cpu.ecx; cpu.div32(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.div32(v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.xor32(cpu.edx, cpu.edx); cpu.edx = v; }
  pc = 0x1203bb61; continue;
 }
 0x1203bb11 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  pc = 0x1203bb1f; continue;
 }
 0x1203bb1f => {
  { let v: u32 = cpu.shr32(cpu.ecx, 1u32); cpu.ecx = v; }
  { let v: u32 = cpu.rcr32(cpu.ebx, 1u32); cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.edx, 1u32); cpu.edx = v; }
  { let v: u32 = cpu.rcr32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.ecx, cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { pc = 0x1203bb1f; continue; }
  pc = 0x1203bb2b; continue;
 }
 0x1203bb2b => {
  { let v = cpu.ebx; cpu.div32(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.mul32(v); }
  { let a = cpu.ecx; let b = cpu.eax; { let v: u32 = b; cpu.ecx = v; } { let v: u32 = a; cpu.eax = v; } }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.mul32(v); }
  { let v: u32 = cpu.add32(cpu.edx, cpu.ecx); cpu.edx = v; }
  if cpu.cf { pc = 0x1203bb4a; continue; }
  pc = 0x1203bb3c; continue;
 }
 0x1203bb3c => {
  { cpu.sub32(cpu.edx, cpu.r32(0xcu32.wrapping_add(cpu.esp))); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1203bb4a; continue; }
  pc = 0x1203bb42; continue;
 }
 0x1203bb42 => {
  if cpu.cf { pc = 0x1203bb52; continue; }
  pc = 0x1203bb44; continue;
 }
 0x1203bb44 => {
  { cpu.sub32(cpu.eax, cpu.r32(0x8u32.wrapping_add(cpu.esp))); }
  if (cpu.cf || cpu.zf) { pc = 0x1203bb52; continue; }
  pc = 0x1203bb4a; continue;
 }
 0x1203bb4a => {
  { let v: u32 = cpu.sub32(cpu.eax, cpu.r32(0x10u32.wrapping_add(cpu.esp))); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.edx, cpu.r32(0x14u32.wrapping_add(cpu.esp))); cpu.edx = v; }
  pc = 0x1203bb52; continue;
 }
 0x1203bb52 => {
  { let v: u32 = cpu.sub32(cpu.eax, cpu.r32(0x8u32.wrapping_add(cpu.esp))); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.edx, cpu.r32(0xcu32.wrapping_add(cpu.esp))); cpu.edx = v; }
  { let v: u32 = cpu.neg32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.edx, 0x0u32); cpu.edx = v; }
  pc = 0x1203bb61; continue;
 }
 0x1203bb61 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203bb65(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203bb65); }
 let mut pc: u32 = 0x1203bb65;
 loop { match pc {
 0x1203bb65 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x12350b04u32; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x1204100cu32); cpu.push(0x1203bb77); cpu.call(t);
  { let v: u32 = cpu.r32(0x12041008u32); cpu.edi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x12350b00u32), cpu.ebx); }
  if cpu.zf { pc = 0x1203bb95; continue; }
  pc = 0x1203bb87; continue;
 }
 0x1203bb87 => {
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x1203bb8a); cpu.call(t);
  { let v = 0x13u32; cpu.push(v); }
  cpu.push(0x1203bb91); f_12038114(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x1203bb95; continue;
 }
 0x1203bb95 => {
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1203bba3); f_1203bbc2(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x1203bbb7; continue; }
  pc = 0x1203bbad; continue;
 }
 0x1203bbad => {
  { let v = 0x13u32; cpu.push(v); }
  cpu.push(0x1203bbb4); f_12038175(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1203bbba; continue;
 }
 0x1203bbb7 => {
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x1203bbba); cpu.call(t);
  pc = 0x1203bbba; continue;
 }
 0x1203bbba => {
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
pub fn f_1203bbc2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203bbc2); }
 let mut pc: u32 = 0x1203bbc2;
 loop { match pc {
 0x1203bbc2 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x1203bbe5; continue; }
  pc = 0x1203bbd0; continue;
 }
 0x1203bbd0 => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if cpu.zf { pc = 0x1203bbe5; continue; }
  pc = 0x1203bbd5; continue;
 }
 0x1203bbd5 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x1203bbeb; continue; }
  pc = 0x1203bbdb; continue;
 }
 0x1203bbdb => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x1203bbe5; continue; }
  pc = 0x1203bbe2; continue;
 }
 0x1203bbe2 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1203bbe5; continue;
 }
 0x1203bbe5 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1203bbe7; continue;
 }
 0x1203bbe7 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203bbeb => {
  { cpu.sub32(cpu.r32(0x1219e7dcu32), cpu.ebx); }
  if !cpu.zf { pc = 0x1203bc06; continue; }
  pc = 0x1203bbf3; continue;
 }
 0x1203bbf3 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x1203bc01; continue; }
  pc = 0x1203bbfa; continue;
 }
 0x1203bbfa => {
  { let v: u16 = (cpu.eax as u8) as u16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1203bc01; continue;
 }
 0x1203bc01 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x1203bbe7; continue;
 }
 0x1203bc06 => {
  { let v: u32 = cpu.r32(0x1204acf0u32); cpu.ecx = v; }
  { let v: u32 = (cpu.eax as u8) as u32; cpu.eax = v; }
  { cpu.and8(cpu.r8(0x1u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))), 0x80u8); }
  if cpu.zf { pc = 0x1203bc64; continue; }
  pc = 0x1203bc16; continue;
 }
 0x1203bc16 => {
  { let v: u32 = cpu.r32(0x1204aefcu32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1203bc4a; continue; }
  pc = 0x1203bc20; continue;
 }
 0x1203bc20 => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1203bc54; continue; }
  pc = 0x1203bc25; continue;
 }
 0x1203bc25 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), cpu.ebx); }
  { let v: u8 = (!cpu.zf) as u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x9u32; cpu.push(v); }
  { let v = cpu.r32(0x1219e7ecu32); cpu.push(v); }
  let t = cpu.r32(0x12041074u32); cpu.push(0x1203bc41); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.r32(0x1204aefcu32); cpu.eax = v; }
  if !cpu.zf { pc = 0x1203bbe7; continue; }
  pc = 0x1203bc4a; continue;
 }
 0x1203bc4a => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), cpu.eax); }
  if cpu.cf { pc = 0x1203bc54; continue; }
  pc = 0x1203bc4f; continue;
 }
 0x1203bc4f => {
  { cpu.sub8(cpu.r8(0x1u32.wrapping_add(cpu.esi)), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x1203bbe7; continue; }
  pc = 0x1203bc54; continue;
 }
 0x1203bc54 => {
  cpu.push(0x1203bc59); f_1203c507(cpu);
  { let v: u32 = 0x2au32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x1203bbe7; continue;
 }
 0x1203bc64 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), cpu.ebx); }
  { let v: u8 = (!cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x9u32; cpu.push(v); }
  { let v = cpu.r32(0x1219e7ecu32); cpu.push(v); }
  let t = cpu.r32(0x12041074u32); cpu.push(0x1203bc81); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1203bc01; continue; }
  pc = 0x1203bc89; continue;
 }
 0x1203bc89 => {
  pc = 0x1203bc54; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203bc90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203bc90); }
 let mut pc: u32 = 0x1203bc90;
 loop { match pc {
 0x1203bc90 => {
  { cpu.sub8((cpu.ecx as u8), 0x40u8); }
  if !cpu.cf { pc = 0x1203bcaa; continue; }
  pc = 0x1203bc95; continue;
 }
 0x1203bc95 => {
  { cpu.sub8((cpu.ecx as u8), 0x20u8); }
  if !cpu.cf { pc = 0x1203bca0; continue; }
  pc = 0x1203bc9a; continue;
 }
 0x1203bc9a => {
  { let v: u32 = cpu.shld32(cpu.edx, cpu.eax, (cpu.ecx & 0xff)); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, (cpu.ecx & 0xff)); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203bca0 => {
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8) & 0x1fu8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.shl32(cpu.edx, (cpu.ecx & 0xff)); cpu.edx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203bcaa => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.xor32(cpu.edx, cpu.edx); cpu.edx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203bcaf(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203bcaf); }
 let mut pc: u32 = 0x1203bcaf;
 loop { match pc {
 0x1203bcaf => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and8((cpu.eax as u8), 0x83u8); }
  if cpu.zf { pc = 0x1203bd86; continue; }
  pc = 0x1203bcbf; continue;
 }
 0x1203bcbf => {
  { cpu.and8((cpu.eax as u8), 0x40u8); }
  if !cpu.zf { pc = 0x1203bd86; continue; }
  pc = 0x1203bcc7; continue;
 }
 0x1203bcc7 => {
  { cpu.and8((cpu.eax as u8), 0x2u8); }
  if cpu.zf { pc = 0x1203bcd5; continue; }
  pc = 0x1203bccb; continue;
 }
 0x1203bccb => {
  { let v: u8 = (cpu.eax as u8) | 0x20u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x1203bd86; continue;
 }
 0x1203bcd5 => {
  { let v: u8 = (cpu.eax as u8) | 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and16((cpu.eax as u16), 0x10cu16); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  if !cpu.zf { pc = 0x1203bce9; continue; }
  pc = 0x1203bce0; continue;
 }
 0x1203bce0 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1203bce6); f_1203b94d(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1203bcee; continue;
 }
 0x1203bce9 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x1203bcee; continue;
 }
 0x1203bcee => {
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x1203bcfc); f_1203e6d3(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1203bd75; continue; }
  pc = 0x1203bd06; continue;
 }
 0x1203bd06 => {
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x1203bd75; continue; }
  pc = 0x1203bd0b; continue;
 }
 0x1203bd0b => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { cpu.and8((cpu.edx as u8), 0x82u8); }
  if !cpu.zf { pc = 0x1203bd4a; continue; }
  pc = 0x1203bd13; continue;
 }
 0x1203bd13 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.sub32(cpu.ecx, 0xffffffffu32); }
  if cpu.zf { pc = 0x1203bd33; continue; }
  pc = 0x1203bd1c; continue;
 }
 0x1203bd1c => {
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.sar32(cpu.edi, 5u32); cpu.edi = v; }
  { let v: u32 = cpu.ecx & 0x1fu32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x123509e0u32.wrapping_add(cpu.edi.wrapping_mul(4))); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edi = v; }
  pc = 0x1203bd38; continue;
 }
 0x1203bd33 => {
  { let v: u32 = 0x1204b3f8u32; cpu.edi = v; }
  pc = 0x1203bd38; continue;
 }
 0x1203bd38 => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u8 = (cpu.ecx as u8) & 0x82u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), 0x82u8); }
  if !cpu.zf { pc = 0x1203bd4a; continue; }
  pc = 0x1203bd44; continue;
 }
 0x1203bd44 => {
  { let v: u8 = ((cpu.edx >> 8) as u8) | 0x20u8; cpu.edx = (cpu.edx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x1203bd4a; continue;
 }
 0x1203bd4a => {
  { cpu.sub32(cpu.r32(0x18u32.wrapping_add(cpu.esi)), 0x200u32); }
  if !cpu.zf { pc = 0x1203bd67; continue; }
  pc = 0x1203bd53; continue;
 }
 0x1203bd53 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.and8((cpu.ecx as u8), 0x8u8); }
  if cpu.zf { pc = 0x1203bd67; continue; }
  pc = 0x1203bd5b; continue;
 }
 0x1203bd5b => {
  { cpu.and8(((cpu.ecx >> 8) as u8), 0x4u8); }
  if !cpu.zf { pc = 0x1203bd67; continue; }
  pc = 0x1203bd60; continue;
 }
 0x1203bd60 => {
  { let v: u32 = 0x1000u32; cpu.w32(0x18u32.wrapping_add(cpu.esi), v); }
  pc = 0x1203bd67; continue;
 }
 0x1203bd67 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203bd75 => {
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x10u32; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x10u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)) | cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)) & 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  pc = 0x1203bd86; continue;
 }
 0x1203bd86 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203bd8b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203bd8b); }
 let mut pc: u32 = 0x1203bd8b;
 loop { match pc {
 0x1203bd8b => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0xffffffffu32); }
  { let v = cpu.esi; cpu.push(v); }
  if cpu.zf { pc = 0x1203bdd7; continue; }
  pc = 0x1203bd96; continue;
 }
 0x1203bd96 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and8((cpu.eax as u8), 0x1u8); }
  if !cpu.zf { pc = 0x1203bda9; continue; }
  pc = 0x1203bda1; continue;
 }
 0x1203bda1 => {
  { cpu.and8((cpu.eax as u8), 0x80u8); }
  if cpu.zf { pc = 0x1203bdd7; continue; }
  pc = 0x1203bda5; continue;
 }
 0x1203bda5 => {
  { cpu.and8((cpu.eax as u8), 0x2u8); }
  if !cpu.zf { pc = 0x1203bdd7; continue; }
  pc = 0x1203bda9; continue;
 }
 0x1203bda9 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esi)), 0x0u32); }
  if !cpu.zf { pc = 0x1203bdb6; continue; }
  pc = 0x1203bdaf; continue;
 }
 0x1203bdaf => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1203bdb5); f_1203b94d(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1203bdb6; continue;
 }
 0x1203bdb6 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x8u32.wrapping_add(cpu.esi))); }
  if !cpu.zf { pc = 0x1203bdc6; continue; }
  pc = 0x1203bdbd; continue;
 }
 0x1203bdbd => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.esi)), 0x0u32); }
  if !cpu.zf { pc = 0x1203bdd7; continue; }
  pc = 0x1203bdc3; continue;
 }
 0x1203bdc3 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x1203bdc6; continue;
 }
 0x1203bdc6 => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.esi)), 0x40u8); }
  if cpu.zf { pc = 0x1203bddd; continue; }
  pc = 0x1203bdcc; continue;
 }
 0x1203bdcc => {
  { let v: u32 = cpu.dec32(cpu.r32(0x0u32.wrapping_add(cpu.esi))); cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x1203bde3; continue; }
  pc = 0x1203bdd4; continue;
 }
 0x1203bdd4 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x1203bdd7; continue;
 }
 0x1203bdd7 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x1203bdda; continue;
 }
 0x1203bdda => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203bddd => {
  { let v: u32 = cpu.dec32(cpu.r32(0x0u32.wrapping_add(cpu.esi))); cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1203bde3; continue;
 }
 0x1203bde3 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x4u32.wrapping_add(cpu.esi))); cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.eax as u8) & 0xefu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8) | 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0xffu32); cpu.eax = v; }
  pc = 0x1203bdda; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203bdf9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203bdf9); }
 let mut pc: u32 = 0x1203bdf9;
 loop { match pc {
 0x1203bdf9 => {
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
  pc = 0x1203be34; continue;
 }
 0x1203be34 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), 0x20u8); }
  if cpu.zf { pc = 0x1203be4a; continue; }
  pc = 0x1203be3b; continue;
 }
 0x1203be3b => {
  { cpu.sub8((cpu.ecx as u8), 0x9u8); }
  if cpu.zf { pc = 0x1203be4a; continue; }
  pc = 0x1203be40; continue;
 }
 0x1203be40 => {
  { cpu.sub8((cpu.ecx as u8), 0xau8); }
  if cpu.zf { pc = 0x1203be4a; continue; }
  pc = 0x1203be45; continue;
 }
 0x1203be45 => {
  { cpu.sub8((cpu.ecx as u8), 0xdu8); }
  if !cpu.zf { pc = 0x1203be4d; continue; }
  pc = 0x1203be4a; continue;
 }
 0x1203be4a => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x1203be34; continue;
 }
 0x1203be4d => {
  { let v = 0x4u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x1203be50; continue;
 }
 0x1203be50 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.eax, 0xbu32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1203c0d3; continue; }
  pc = 0x1203be5c; continue;
 }
 0x1203be5c => {
  pc = cpu.r32(0x1203c29au32.wrapping_add(cpu.eax.wrapping_mul(4))); continue;
 }
 0x1203be63 => {
  { cpu.sub8((cpu.ebx as u8), 0x31u8); }
  if (cpu.sf != cpu.of) { pc = 0x1203be74; continue; }
  pc = 0x1203be68; continue;
 }
 0x1203be68 => {
  { cpu.sub8((cpu.ebx as u8), 0x39u8); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1203be74; continue; }
  pc = 0x1203be6d; continue;
 }
 0x1203be6d => {
  { let v = 0x3u32; cpu.push(v); }
  pc = 0x1203c091; continue;
 }
 0x1203be74 => {
  { cpu.sub8((cpu.ebx as u8), cpu.r8(0x1204af00u32)); }
  if !cpu.zf { pc = 0x1203be83; continue; }
  pc = 0x1203be7c; continue;
 }
 0x1203be7c => {
  { let v = 0x5u32; cpu.push(v); }
  pc = 0x1203c0c9; continue;
 }
 0x1203be83 => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, 0x2bu32); cpu.eax = v; }
  if cpu.zf { pc = 0x1203bea9; continue; }
  pc = 0x1203be8b; continue;
 }
 0x1203be8b => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x1203be9d; continue; }
  pc = 0x1203be8f; continue;
 }
 0x1203be8f => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x3u32); cpu.eax = v; }
  if !cpu.zf { pc = 0x1203c16c; continue; }
  pc = 0x1203be98; continue;
 }
 0x1203be98 => {
  pc = 0x1203bf2c; continue;
 }
 0x1203be9d => {
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = 0x8000u32; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x1203be50; continue;
 }
 0x1203bea9 => {
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x1203be50; continue;
 }
 0x1203beb2 => {
  { cpu.sub8((cpu.ebx as u8), 0x31u8); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  if (cpu.sf != cpu.of) { pc = 0x1203bebf; continue; }
  pc = 0x1203beba; continue;
 }
 0x1203beba => {
  { cpu.sub8((cpu.ebx as u8), 0x39u8); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1203be6d; continue; }
  pc = 0x1203bebf; continue;
 }
 0x1203bebf => {
  { cpu.sub8((cpu.ebx as u8), cpu.r8(0x1204af00u32)); }
  if cpu.zf { pc = 0x1203bf87; continue; }
  pc = 0x1203becb; continue;
 }
 0x1203becb => {
  { cpu.sub8((cpu.ebx as u8), 0x2bu8); }
  if cpu.zf { pc = 0x1203bf01; continue; }
  pc = 0x1203bed0; continue;
 }
 0x1203bed0 => {
  { cpu.sub8((cpu.ebx as u8), 0x2du8); }
  if cpu.zf { pc = 0x1203bf01; continue; }
  pc = 0x1203bed5; continue;
 }
 0x1203bed5 => {
  { cpu.sub8((cpu.ebx as u8), 0x30u8); }
  if cpu.zf { pc = 0x1203bf2c; continue; }
  pc = 0x1203beda; continue;
 }
 0x1203beda => {
  { cpu.sub8((cpu.ebx as u8), 0x43u8); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1203c16c; continue; }
  pc = 0x1203bee3; continue;
 }
 0x1203bee3 => {
  { cpu.sub8((cpu.ebx as u8), 0x45u8); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1203befa; continue; }
  pc = 0x1203bee8; continue;
 }
 0x1203bee8 => {
  { cpu.sub8((cpu.ebx as u8), 0x63u8); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1203c16c; continue; }
  pc = 0x1203bef1; continue;
 }
 0x1203bef1 => {
  { cpu.sub8((cpu.ebx as u8), 0x65u8); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1203c16c; continue; }
  pc = 0x1203befa; continue;
 }
 0x1203befa => {
  { let v = 0x6u32; cpu.push(v); }
  pc = 0x1203c0c9; continue;
 }
 0x1203bf01 => {
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = 0xbu32; cpu.push(v); }
  pc = 0x1203c0c9; continue;
 }
 0x1203bf09 => {
  { cpu.sub8((cpu.ebx as u8), 0x31u8); }
  if (cpu.sf != cpu.of) { pc = 0x1203bf17; continue; }
  pc = 0x1203bf0e; continue;
 }
 0x1203bf0e => {
  { cpu.sub8((cpu.ebx as u8), 0x39u8); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1203be6d; continue; }
  pc = 0x1203bf17; continue;
 }
 0x1203bf17 => {
  { cpu.sub8((cpu.ebx as u8), cpu.r8(0x1204af00u32)); }
  if cpu.zf { pc = 0x1203be7c; continue; }
  pc = 0x1203bf23; continue;
 }
 0x1203bf23 => {
  { cpu.sub8((cpu.ebx as u8), 0x30u8); }
  if !cpu.zf { pc = 0x1203c0e1; continue; }
  pc = 0x1203bf2c; continue;
 }
 0x1203bf2c => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  pc = 0x1203be50; continue;
 }
 0x1203bf33 => {
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203bf36; continue;
 }
 0x1203bf36 => {
  { cpu.sub32(cpu.r32(0x1204aefcu32), cpu.edx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1203bf4f; continue; }
  pc = 0x1203bf3e; continue;
 }
 0x1203bf3e => {
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203bf48); f_1203800a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  pc = 0x1203bf5d; continue;
 }
 0x1203bf4f => {
  { let v: u32 = cpu.r32(0x1204acf0u32); cpu.ecx = v; }
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & cpu.esi; cpu.eax = v; }
  pc = 0x1203bf5d; continue;
 }
 0x1203bf5d => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1203bf7f; continue; }
  pc = 0x1203bf61; continue;
 }
 0x1203bf61 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x19u32); }
  if !cpu.cf { pc = 0x1203bf77; continue; }
  pc = 0x1203bf67; continue;
 }
 0x1203bf67 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8).wrapping_sub(0x30u8); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1203bf7a; continue;
 }
 0x1203bf77 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203bf7a; continue;
 }
 0x1203bf7a => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x1203bf36; continue;
 }
 0x1203bf7f => {
  { cpu.sub8((cpu.ebx as u8), cpu.r8(0x1204af00u32)); }
  if !cpu.zf { pc = 0x1203bfee; continue; }
  pc = 0x1203bf87; continue;
 }
 0x1203bf87 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x1203be50; continue;
 }
 0x1203bf8e => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x1203bfa7; continue; }
  pc = 0x1203bf9a; continue;
 }
 0x1203bf9a => {
  { cpu.sub8((cpu.ebx as u8), 0x30u8); }
  if !cpu.zf { pc = 0x1203bfa7; continue; }
  pc = 0x1203bf9f; continue;
 }
 0x1203bf9f => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x1203bf9a; continue;
 }
 0x1203bfa7 => {
  { cpu.sub32(cpu.r32(0x1204aefcu32), cpu.edx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1203bfc0; continue; }
  pc = 0x1203bfaf; continue;
 }
 0x1203bfaf => {
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203bfb9); f_1203800a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  pc = 0x1203bfce; continue;
 }
 0x1203bfc0 => {
  { let v: u32 = cpu.r32(0x1204acf0u32); cpu.ecx = v; }
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & cpu.esi; cpu.eax = v; }
  pc = 0x1203bfce; continue;
 }
 0x1203bfce => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1203bfee; continue; }
  pc = 0x1203bfd2; continue;
 }
 0x1203bfd2 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x19u32); }
  if !cpu.cf { pc = 0x1203bfe9; continue; }
  pc = 0x1203bfd8; continue;
 }
 0x1203bfd8 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8).wrapping_sub(0x30u8); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1203bfe9; continue;
 }
 0x1203bfe9 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x1203bfa7; continue;
 }
 0x1203bfee => {
  { cpu.sub8((cpu.ebx as u8), 0x2bu8); }
  if cpu.zf { pc = 0x1203bf01; continue; }
  pc = 0x1203bff7; continue;
 }
 0x1203bff7 => {
  { cpu.sub8((cpu.ebx as u8), 0x2du8); }
  if cpu.zf { pc = 0x1203bf01; continue; }
  pc = 0x1203c000; continue;
 }
 0x1203c000 => {
  pc = 0x1203beda; continue;
 }
 0x1203c005 => {
  { cpu.sub32(cpu.r32(0x1204aefcu32), cpu.edx); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1203c021; continue; }
  pc = 0x1203c010; continue;
 }
 0x1203c010 => {
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203c01a); f_1203800a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  pc = 0x1203c02f; continue;
 }
 0x1203c021 => {
  { let v: u32 = cpu.r32(0x1204acf0u32); cpu.ecx = v; }
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & cpu.esi; cpu.eax = v; }
  pc = 0x1203c02f; continue;
 }
 0x1203c02f => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1203c0e1; continue; }
  pc = 0x1203c037; continue;
 }
 0x1203c037 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x1203c092; continue;
 }
 0x1203c03b => {
  { let v: u32 = 0xfffffffeu32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { cpu.sub8((cpu.ebx as u8), 0x31u8); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  if (cpu.sf != cpu.of) { pc = 0x1203c04b; continue; }
  pc = 0x1203c046; continue;
 }
 0x1203c046 => {
  { cpu.sub8((cpu.ebx as u8), 0x39u8); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1203c08f; continue; }
  pc = 0x1203c04b; continue;
 }
 0x1203c04b => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, 0x2bu32); cpu.eax = v; }
  if cpu.zf { pc = 0x1203c0c7; continue; }
  pc = 0x1203c053; continue;
 }
 0x1203c053 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x1203c0bb; continue; }
  pc = 0x1203c057; continue;
 }
 0x1203c057 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x3u32); cpu.eax = v; }
  if !cpu.zf { pc = 0x1203c16f; continue; }
  pc = 0x1203c060; continue;
 }
 0x1203c060 => {
  { let v = 0x8u32; cpu.push(v); }
  pc = 0x1203c0c9; continue;
 }
 0x1203c064 => {
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203c067; continue;
 }
 0x1203c067 => {
  { cpu.sub8((cpu.ebx as u8), 0x30u8); }
  if !cpu.zf { pc = 0x1203c071; continue; }
  pc = 0x1203c06c; continue;
 }
 0x1203c06c => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x1203c067; continue;
 }
 0x1203c071 => {
  { cpu.sub8((cpu.ebx as u8), 0x31u8); }
  if (cpu.sf != cpu.of) { pc = 0x1203c16c; continue; }
  pc = 0x1203c07a; continue;
 }
 0x1203c07a => {
  { cpu.sub8((cpu.ebx as u8), 0x39u8); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1203c16c; continue; }
  pc = 0x1203c083; continue;
 }
 0x1203c083 => {
  pc = 0x1203c08f; continue;
 }
 0x1203c085 => {
  { cpu.sub8((cpu.ebx as u8), 0x31u8); }
  if (cpu.sf != cpu.of) { pc = 0x1203c098; continue; }
  pc = 0x1203c08a; continue;
 }
 0x1203c08a => {
  { cpu.sub8((cpu.ebx as u8), 0x39u8); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1203c098; continue; }
  pc = 0x1203c08f; continue;
 }
 0x1203c08f => {
  { let v = 0x9u32; cpu.push(v); }
  pc = 0x1203c091; continue;
 }
 0x1203c091 => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x1203c092; continue;
 }
 0x1203c092 => {
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  pc = 0x1203be50; continue;
 }
 0x1203c098 => {
  { cpu.sub8((cpu.ebx as u8), 0x30u8); }
  if !cpu.zf { pc = 0x1203c0e1; continue; }
  pc = 0x1203c09d; continue;
 }
 0x1203c09d => {
  pc = 0x1203c060; continue;
 }
 0x1203c09f => {
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x1203c0cf; continue; }
  pc = 0x1203c0a5; continue;
 }
 0x1203c0a5 => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u32 = cpu.sub32(cpu.eax, 0x2bu32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x1203c0c7; continue; }
  pc = 0x1203c0b3; continue;
 }
 0x1203c0b3 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x1203c16f; continue; }
  pc = 0x1203c0bb; continue;
 }
 0x1203c0bb => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v = 0x7u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x1203be50; continue;
 }
 0x1203c0c7 => {
  { let v = 0x7u32; cpu.push(v); }
  pc = 0x1203c0c9; continue;
 }
 0x1203c0c9 => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x1203be50; continue;
 }
 0x1203c0cf => {
  { let v = 0xau32; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x1203c0d3; continue;
 }
 0x1203c0d3 => {
  { cpu.sub32(cpu.eax, 0xau32); }
  if cpu.zf { pc = 0x1203c171; continue; }
  pc = 0x1203c0dc; continue;
 }
 0x1203c0dc => {
  pc = 0x1203be50; continue;
 }
 0x1203c0e1 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  pc = 0x1203c171; continue;
 }
 0x1203c0e9 => {
  { let v: u32 = 0x1u32; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x1203c0f2; continue;
 }
 0x1203c0f2 => {
  { cpu.sub32(cpu.r32(0x1204aefcu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1203c10a; continue; }
  pc = 0x1203c0fb; continue;
 }
 0x1203c0fb => {
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203c106); f_1203800a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1203c119; continue;
 }
 0x1203c10a => {
  { let v: u32 = cpu.r32(0x1204acf0u32); cpu.ecx = v; }
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x4u32; cpu.eax = v; }
  pc = 0x1203c119; continue;
 }
 0x1203c119 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1203c139; continue; }
  pc = 0x1203c11d; continue;
 }
 0x1203c11d => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x1450u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1203c134; continue; }
  pc = 0x1203c12f; continue;
 }
 0x1203c12f => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x1203c0f2; continue;
 }
 0x1203c134 => {
  { let v: u32 = 0x1451u32; cpu.esi = v; }
  pc = 0x1203c139; continue;
 }
 0x1203c139 => {
  { let v: u32 = cpu.esi; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203c13c; continue;
 }
 0x1203c13c => {
  { cpu.sub32(cpu.r32(0x1204aefcu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1203c154; continue; }
  pc = 0x1203c145; continue;
 }
 0x1203c145 => {
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203c150); f_1203800a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1203c163; continue;
 }
 0x1203c154 => {
  { let v: u32 = cpu.r32(0x1204acf0u32); cpu.ecx = v; }
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x4u32; cpu.eax = v; }
  pc = 0x1203c163; continue;
 }
 0x1203c163 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1203c16c; continue; }
  pc = 0x1203c167; continue;
 }
 0x1203c167 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x1203c13c; continue;
 }
 0x1203c16c => {
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  pc = 0x1203c171; continue;
 }
 0x1203c16f => {
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  pc = 0x1203c171; continue;
 }
 0x1203c171 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if cpu.zf { pc = 0x1203c259; continue; }
  pc = 0x1203c180; continue;
 }
 0x1203c180 => {
  { let v = 0x18u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), cpu.eax); }
  if (cpu.cf || cpu.zf) { pc = 0x1203c19d; continue; }
  pc = 0x1203c188; continue;
 }
 0x1203c188 => {
  { cpu.sub8(cpu.r8(0xffffffbbu32.wrapping_add(cpu.ebp)), 0x5u8); }
  if (cpu.sf != cpu.of) { pc = 0x1203c191; continue; }
  pc = 0x1203c18e; continue;
 }
 0x1203c18e => {
  { let v: u8 = cpu.inc8(cpu.r8(0xffffffbbu32.wrapping_add(cpu.ebp))); cpu.w8(0xffffffbbu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203c191; continue;
 }
 0x1203c191 => {
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203c1a0; continue;
 }
 0x1203c19d => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x1203c1a0; continue;
 }
 0x1203c1a0 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if (cpu.cf || cpu.zf) { pc = 0x1203c24f; continue; }
  pc = 0x1203c1aa; continue;
 }
 0x1203c1aa => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); }
  if !cpu.zf { pc = 0x1203c1b8; continue; }
  pc = 0x1203c1b0; continue;
 }
 0x1203c1b0 => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203c1aa; continue;
 }
 0x1203c1b8 => {
  { let v: u32 = 0xffffffc0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffa4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203c1c8); f_1203e379(cpu);
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if (cpu.sf == cpu.of) { pc = 0x1203c1d7; continue; }
  pc = 0x1203c1d5; continue;
 }
 0x1203c1d5 => {
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  pc = 0x1203c1d7; continue;
 }
 0x1203c1d7 => {
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if !cpu.zf { pc = 0x1203c1e2; continue; }
  pc = 0x1203c1df; continue;
 }
 0x1203c1df => {
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x18u32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  pc = 0x1203c1e2; continue;
 }
 0x1203c1e2 => {
  { cpu.sub32(cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if !cpu.zf { pc = 0x1203c1ea; continue; }
  pc = 0x1203c1e7; continue;
 }
 0x1203c1e7 => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.r32(0x1cu32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  pc = 0x1203c1ea; continue;
 }
 0x1203c1ea => {
  { cpu.sub32(cpu.eax, 0x1450u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1203c221; continue; }
  pc = 0x1203c1f1; continue;
 }
 0x1203c1f1 => {
  { let v: u32 = 0x1u32; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203c1f8; continue;
 }
 0x1203c1f8 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  pc = 0x1203c204; continue;
 }
 0x1203c204 => {
  { cpu.sub32(cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x1203c26a; continue; }
  pc = 0x1203c20a; continue;
 }
 0x1203c20a => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = 0x7fffu32; cpu.eax = v; }
  { let v: u32 = 0x80000000u32; cpu.esi = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = 0x2u32; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203c27f; continue;
 }
 0x1203c221 => {
  { cpu.sub32(cpu.eax, 0xffffebb0u32); }
  if (cpu.sf == cpu.of) { pc = 0x1203c231; continue; }
  pc = 0x1203c228; continue;
 }
 0x1203c228 => {
  { let v: u32 = 0x1u32; cpu.w32(0xffffffd0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203c1f8; continue;
 }
 0x1203c231 => {
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffc0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203c23e); f_1203eb31(cpu);
  { let v: u32 = cpu.r32(0xffffffc0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffc2u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xffffffc6u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xffffffcau32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1203c204; continue;
 }
 0x1203c24f => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x1203c204; continue;
 }
 0x1203c259 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = 0x4u32; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203c27f; continue;
 }
 0x1203c26a => {
  { cpu.sub32(cpu.r32(0xffffffd0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x1203c27f; continue; }
  pc = 0x1203c270; continue;
 }
 0x1203c270 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203c27f; continue;
 }
 0x1203c27f => {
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
pub fn f_1203c29a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203c29a); }
 let mut pc: u32 = 0x1203c29a;
 loop { match pc {
 0x1203c29a => {
  cpu.unimplemented(0x1203c29a, "Arpl");
  { let v: u32 = cpu.edx.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xbf331203u32.wrapping_add(cpu.edi)) | cpu.edi; cpu.w32(0xbf331203u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.add32(cpu.edx, cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.edx = v; }
  cpu.call(0x1203c2aa); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203c2ca(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203c2ca); }
 let mut pc: u32 = 0x1203c2ca;
 loop { match pc {
 0x1203c2ca => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x12041990u32; cpu.push(v); }
  { let v = 0x120367c8u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x1219e90cu32); cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if !cpu.zf { pc = 0x1203c339; continue; }
  pc = 0x1203c2fb; continue;
 }
 0x1203c2fb => {
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x12041630u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x120410ccu32); cpu.push(0x1203c30f); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1203c317; continue; }
  pc = 0x1203c313; continue;
 }
 0x1203c313 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x1203c334; continue;
 }
 0x1203c317 => {
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1204162cu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x120410c8u32); cpu.push(0x1203c329); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1203c3ff; continue; }
  pc = 0x1203c331; continue;
 }
 0x1203c331 => {
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x1203c334; continue;
 }
 0x1203c334 => {
  { let v: u32 = cpu.eax; cpu.w32(0x1219e90cu32, v); }
  pc = 0x1203c339; continue;
 }
 0x1203c339 => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x1203c362; continue; }
  pc = 0x1203c33e; continue;
 }
 0x1203c33e => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if !cpu.zf { pc = 0x1203c34a; continue; }
  pc = 0x1203c345; continue;
 }
 0x1203c345 => {
  { let v: u32 = cpu.r32(0x1219e7dcu32); cpu.eax = v; }
  pc = 0x1203c34a; continue;
 }
 0x1203c34a => {
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x120410c8u32); cpu.push(0x1203c35d); cpu.call(t);
  pc = 0x1203c401; continue;
 }
 0x1203c362 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x1203c3ff; continue; }
  pc = 0x1203c36b; continue;
 }
 0x1203c36b => {
  { cpu.sub32(cpu.r32(0x18u32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if !cpu.zf { pc = 0x1203c378; continue; }
  pc = 0x1203c370; continue;
 }
 0x1203c370 => {
  { let v: u32 = cpu.r32(0x1219e7ecu32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203c378; continue;
 }
 0x1203c378 => {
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
  let t = cpu.r32(0x12041074u32); cpu.push(0x1203c395); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x1203c3ff; continue; }
  pc = 0x1203c39c; continue;
 }
 0x1203c39c => {
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x3u32); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) & 0xfcu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.push(0x1203c3ae); f_12034880(cpu);
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1203c3be); f_1203aeb0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1203c3ce; continue;
 }
 0x1203c3ce => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x1203c3ff; continue; }
  pc = 0x1203c3d6; continue;
 }
 0x1203c3d6 => {
  { let v = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x12041074u32); cpu.push(0x1203c3eb); cpu.call(t);
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x1203c3ff; continue; }
  pc = 0x1203c3ef; continue;
 }
 0x1203c3ef => {
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x120410ccu32); cpu.push(0x1203c3fd); cpu.call(t);
  pc = 0x1203c401; continue;
 }
 0x1203c3ff => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1203c401; continue;
 }
 0x1203c401 => {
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
pub fn f_1203c3c3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203c3c3); }
 let mut pc: u32 = 0x1203c3c3;
 loop { match pc {
 0x1203c3c3 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203c3c7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203c3c7); }
 let mut pc: u32 = 0x1203c3c7;
 loop { match pc {
 0x1203c3c7 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esp = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x1203c3ff; continue; }
  pc = 0x1203c3d6; continue;
 }
 0x1203c3d6 => {
  { let v = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x12041074u32); cpu.push(0x1203c3eb); cpu.call(t);
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x1203c3ff; continue; }
  pc = 0x1203c3ef; continue;
 }
 0x1203c3ef => {
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x120410ccu32); cpu.push(0x1203c3fd); cpu.call(t);
  pc = 0x1203c401; continue;
 }
 0x1203c3ff => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1203c401; continue;
 }
 0x1203c401 => {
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
pub fn f_1203c494(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203c494); }
 let mut pc: u32 = 0x1203c494;
 loop { match pc {
 0x1203c494 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1203c49a); f_1203c510(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x1204b570u32; cpu.eax = v; }
  pc = 0x1203c4a7; continue;
 }
 0x1203c4a7 => {
  { cpu.sub32(cpu.ecx, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x1203c4cd; continue; }
  pc = 0x1203c4ab; continue;
 }
 0x1203c4ab => {
  { let v: u32 = cpu.eax.wrapping_add(0x8u32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.eax, 0x1204b6d8u32); }
  if (cpu.sf != cpu.of) { pc = 0x1203c4a7; continue; }
  pc = 0x1203c4b6; continue;
 }
 0x1203c4b6 => {
  { cpu.sub32(cpu.ecx, 0x13u32); }
  if cpu.cf { pc = 0x1203c4dd; continue; }
  pc = 0x1203c4bb; continue;
 }
 0x1203c4bb => {
  { cpu.sub32(cpu.ecx, 0x24u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1203c4dd; continue; }
  pc = 0x1203c4c0; continue;
 }
 0x1203c4c0 => {
  cpu.push(0x1203c4c5); f_1203c507(cpu);
  { let v: u32 = 0xdu32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203c4cd => {
  cpu.push(0x1203c4d2); f_1203c507(cpu);
  { let v: u32 = cpu.r32(0x1204b574u32.wrapping_add(cpu.esi.wrapping_mul(8))); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203c4dd => {
  { cpu.sub32(cpu.ecx, 0xbcu32); }
  if cpu.cf { pc = 0x1203c4fa; continue; }
  pc = 0x1203c4e5; continue;
 }
 0x1203c4e5 => {
  { cpu.sub32(cpu.ecx, 0xcau32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1203c4fa; continue; }
  pc = 0x1203c4ed; continue;
 }
 0x1203c4ed => {
  cpu.push(0x1203c4f2); f_1203c507(cpu);
  { let v: u32 = 0x8u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203c4fa => {
  cpu.push(0x1203c4ff); f_1203c507(cpu);
  { let v: u32 = 0x16u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203c507(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203c507); }
 let mut pc: u32 = 0x1203c507;
 loop { match pc {
 0x1203c507 => {
  cpu.push(0x1203c50c); f_12036601(cpu);
  { let v: u32 = cpu.add32(cpu.eax, 0x8u32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203c510(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203c510); }
 let mut pc: u32 = 0x1203c510;
 loop { match pc {
 0x1203c510 => {
  cpu.push(0x1203c515); f_12036601(cpu);
  { let v: u32 = cpu.add32(cpu.eax, 0xcu32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203c519(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203c519); }
 let mut pc: u32 = 0x1203c519;
 loop { match pc {
 0x1203c519 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x12u32; cpu.push(v); }
  { let v: u32 = cpu.edi | 0xffffffffu32; cpu.edi = v; }
  cpu.push(0x1203c529); f_12038114(cpu);
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x123509e0u32; cpu.ebp = v; }
  pc = 0x1203c539; continue;
 }
 0x1203c539 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1203c5dd; continue; }
  pc = 0x1203c544; continue;
 }
 0x1203c544 => {
  { let v: u32 = 0x480u32.wrapping_add(cpu.esi); cpu.eax = v; }
  pc = 0x1203c54a; continue;
 }
 0x1203c54a => {
  { cpu.sub32(cpu.esi, cpu.eax); }
  if !cpu.cf { pc = 0x1203c5c2; continue; }
  pc = 0x1203c54e; continue;
 }
 0x1203c54e => {
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.esi)), 0x1u8); }
  if !cpu.zf { pc = 0x1203c598; continue; }
  pc = 0x1203c554; continue;
 }
 0x1203c554 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esi)), 0x0u32); }
  if !cpu.zf { pc = 0x1203c57d; continue; }
  pc = 0x1203c55a; continue;
 }
 0x1203c55a => {
  { let v = 0x11u32; cpu.push(v); }
  cpu.push(0x1203c561); f_12038114(cpu);
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esi)), 0x0u32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x1203c575; continue; }
  pc = 0x1203c568; continue;
 }
 0x1203c568 => {
  { let v: u32 = 0xcu32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x12041058u32); cpu.push(0x1203c572); cpu.call(t);
  { let v: u32 = cpu.inc32(cpu.r32(0x8u32.wrapping_add(cpu.esi))); cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x1203c575; continue;
 }
 0x1203c575 => {
  { let v = 0x11u32; cpu.push(v); }
  cpu.push(0x1203c57c); f_12038175(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1203c57d; continue;
 }
 0x1203c57d => {
  { let v: u32 = 0xcu32.wrapping_add(cpu.esi); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x12041060u32); cpu.push(0x1203c587); cpu.call(t);
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.esi)), 0x1u8); }
  if cpu.zf { pc = 0x1203c5a5; continue; }
  pc = 0x1203c58d; continue;
 }
 0x1203c58d => {
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x12041064u32); cpu.push(0x1203c594); cpu.call(t);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  pc = 0x1203c598; continue;
 }
 0x1203c598 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x24u32); cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x480u32); cpu.eax = v; }
  pc = 0x1203c54a; continue;
 }
 0x1203c5a5 => {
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
  if !cpu.zf { pc = 0x1203c62b; continue; }
  pc = 0x1203c5be; continue;
 }
 0x1203c5be => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  pc = 0x1203c5c2; continue;
 }
 0x1203c5c2 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)).wrapping_add(0x20u32); cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebp.wrapping_add(0x4u32); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.ebp, 0x12350ae0u32); }
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { pc = 0x1203c539; continue; }
  pc = 0x1203c5db; continue;
 }
 0x1203c5db => {
  pc = 0x1203c62b; continue;
 }
 0x1203c5dd => {
  { let v: u32 = 0x480u32; cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1203c5e8); f_12035606(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x1203c62b; continue; }
  pc = 0x1203c5ed; continue;
 }
 0x1203c5ed => {
  { let v: u32 = cpu.r32(0x12350ae0u32).wrapping_add(0x20u32); cpu.w32(0x12350ae0u32, v); }
  { let v: u32 = 0x123509e0u32.wrapping_add(cpu.ebx.wrapping_mul(4)); cpu.ecx = v; }
  { let v: u32 = 0x480u32.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1203c603; continue;
 }
 0x1203c603 => {
  { cpu.sub32(cpu.eax, cpu.edx); }
  if !cpu.cf { pc = 0x1203c61f; continue; }
  pc = 0x1203c607; continue;
 }
 0x1203c607 => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.eax)) & 0x0u8; cpu.w8(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) | 0xffffffffu32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)) & 0x0u32; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = 0xau8; cpu.w8(0x5u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x24u32); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.esi); cpu.edx = v; }
  pc = 0x1203c603; continue;
 }
 0x1203c61f => {
  { let v: u32 = cpu.shl32(cpu.ebx, 5u32); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1203c62a); f_1203c779(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1203c62b; continue;
 }
 0x1203c62b => {
  { let v = 0x12u32; cpu.push(v); }
  cpu.push(0x1203c632); f_12038175(cpu);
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
pub fn f_1203c63c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203c63c); }
 let mut pc: u32 = 0x1203c63c;
 loop { match pc {
 0x1203c63c => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.sub32(cpu.ecx, cpu.r32(0x12350ae0u32)); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.cf { pc = 0x1203c69f; continue; }
  pc = 0x1203c64a; continue;
 }
 0x1203c64a => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 5u32); cpu.eax = v; }
  { let v: u32 = 0x123509e0u32.wrapping_add(cpu.eax.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 2u32); cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))), 0xffffffffu32); }
  if !cpu.zf { pc = 0x1203c69f; continue; }
  pc = 0x1203c669; continue;
 }
 0x1203c669 => {
  { cpu.sub32(cpu.r32(0x1219e710u32), 0x1u32); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  if !cpu.zf { pc = 0x1203c695; continue; }
  pc = 0x1203c677; continue;
 }
 0x1203c677 => {
  { let v: u32 = cpu.sub32(cpu.ecx, 0x0u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x1203c68c; continue; }
  pc = 0x1203c67c; continue;
 }
 0x1203c67c => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if cpu.zf { pc = 0x1203c687; continue; }
  pc = 0x1203c67f; continue;
 }
 0x1203c67f => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { pc = 0x1203c695; continue; }
  pc = 0x1203c682; continue;
 }
 0x1203c682 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0xfffffff4u32; cpu.push(v); }
  pc = 0x1203c68f; continue;
 }
 0x1203c687 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0xfffffff5u32; cpu.push(v); }
  pc = 0x1203c68f; continue;
 }
 0x1203c68c => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0xfffffff6u32; cpu.push(v); }
  pc = 0x1203c68f; continue;
 }
 0x1203c68f => {
  let t = cpu.r32(0x120410d0u32); cpu.push(0x1203c695); cpu.call(t);
  pc = 0x1203c695; continue;
 }
 0x1203c695 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x1203c6b5; continue;
 }
 0x1203c69f => {
  cpu.push(0x1203c6a4); f_1203c507(cpu);
  { let v: u32 = 0x9u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x1203c6af); f_1203c510(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) & 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x1203c6b5; continue;
 }
 0x1203c6b5 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203c6b8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203c6b8); }
 let mut pc: u32 = 0x1203c6b8;
 loop { match pc {
 0x1203c6b8 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.sub32(cpu.ecx, cpu.r32(0x12350ae0u32)); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.cf { pc = 0x1203c71e; continue; }
  pc = 0x1203c6c6; continue;
 }
 0x1203c6c6 => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 5u32); cpu.eax = v; }
  { let v: u32 = 0x123509e0u32.wrapping_add(cpu.eax.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 2u32); cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.eax)), 0x1u8); }
  if cpu.zf { pc = 0x1203c71e; continue; }
  pc = 0x1203c6e7; continue;
 }
 0x1203c6e7 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0xffffffffu32); }
  if cpu.zf { pc = 0x1203c71e; continue; }
  pc = 0x1203c6ec; continue;
 }
 0x1203c6ec => {
  { cpu.sub32(cpu.r32(0x1219e710u32), 0x1u32); }
  if !cpu.zf { pc = 0x1203c714; continue; }
  pc = 0x1203c6f5; continue;
 }
 0x1203c6f5 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.ecx, cpu.eax); cpu.ecx = v; }
  if cpu.zf { pc = 0x1203c70b; continue; }
  pc = 0x1203c6fb; continue;
 }
 0x1203c6fb => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if cpu.zf { pc = 0x1203c706; continue; }
  pc = 0x1203c6fe; continue;
 }
 0x1203c6fe => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { pc = 0x1203c714; continue; }
  pc = 0x1203c701; continue;
 }
 0x1203c701 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0xfffffff4u32; cpu.push(v); }
  pc = 0x1203c70e; continue;
 }
 0x1203c706 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0xfffffff5u32; cpu.push(v); }
  pc = 0x1203c70e; continue;
 }
 0x1203c70b => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0xfffffff6u32; cpu.push(v); }
  pc = 0x1203c70e; continue;
 }
 0x1203c70e => {
  let t = cpu.r32(0x120410d0u32); cpu.push(0x1203c714); cpu.call(t);
  pc = 0x1203c714; continue;
 }
 0x1203c714 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))) | 0xffffffffu32; cpu.w32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1203c734; continue;
 }
 0x1203c71e => {
  cpu.push(0x1203c723); f_1203c507(cpu);
  { let v: u32 = 0x9u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x1203c72e); f_1203c510(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) & 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x1203c734; continue;
 }
 0x1203c734 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203c737(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203c737); }
 let mut pc: u32 = 0x1203c737;
 loop { match pc {
 0x1203c737 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x12350ae0u32)); }
  if !cpu.cf { pc = 0x1203c762; continue; }
  pc = 0x1203c743; continue;
 }
 0x1203c743 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x123509e0u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ecx = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4))), 0x1u8); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  if cpu.zf { pc = 0x1203c762; continue; }
  pc = 0x1203c75f; continue;
 }
 0x1203c75f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203c762 => {
  cpu.push(0x1203c767); f_1203c507(cpu);
  { let v: u32 = 0x9u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x1203c772); f_1203c510(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) & 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203c779(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203c779); }
 let mut pc: u32 = 0x1203c779;
 loop { match pc {
 0x1203c779 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x123509e0u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.esi = v; }
  { let v: u32 = 0x123509e0u32.wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.ebx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.edi = v; }
  { let v: u32 = cpu.shl32(cpu.edi, 2u32); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.edi); cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esi)), 0x0u32); }
  if !cpu.zf { pc = 0x1203c7c7; continue; }
  pc = 0x1203c7a4; continue;
 }
 0x1203c7a4 => {
  { let v = 0x11u32; cpu.push(v); }
  cpu.push(0x1203c7ab); f_12038114(cpu);
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esi)), 0x0u32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x1203c7bf; continue; }
  pc = 0x1203c7b2; continue;
 }
 0x1203c7b2 => {
  { let v: u32 = 0xcu32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x12041058u32); cpu.push(0x1203c7bc); cpu.call(t);
  { let v: u32 = cpu.inc32(cpu.r32(0x8u32.wrapping_add(cpu.esi))); cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x1203c7bf; continue;
 }
 0x1203c7bf => {
  { let v = 0x11u32; cpu.push(v); }
  cpu.push(0x1203c7c6); f_12038175(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1203c7c7; continue;
 }
 0x1203c7c7 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.eax).wrapping_add(cpu.edi.wrapping_mul(1)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x12041060u32); cpu.push(0x1203c7d4); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203c7d8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203c7d8); }
 let mut pc: u32 = 0x1203c7d8;
 loop { match pc {
 0x1203c7d8 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x123509e0u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x12041064u32); cpu.push(0x1203c7f9); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203c7fa(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203c7fa); }
 let mut pc: u32 = 0x1203c7fa;
 loop { match pc {
 0x1203c7fa => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.r32(0x12350ae0u32)); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.cf { pc = 0x1203c87b; continue; }
  pc = 0x1203c809; continue;
 }
 0x1203c809 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 5u32); cpu.eax = v; }
  { let v: u32 = 0x123509e0u32.wrapping_add(cpu.eax.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 2u32); cpu.esi = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))), 0x1u8); }
  if cpu.zf { pc = 0x1203c87b; continue; }
  pc = 0x1203c829; continue;
 }
 0x1203c829 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1203c82f); f_1203c779(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))), 0x1u8); }
  if cpu.zf { pc = 0x1203c862; continue; }
  pc = 0x1203c839; continue;
 }
 0x1203c839 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1203c83f); f_1203c737(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x120410d4u32); cpu.push(0x1203c847); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1203c855; continue; }
  pc = 0x1203c84b; continue;
 }
 0x1203c84b => {
  let t = cpu.r32(0x12041040u32); cpu.push(0x1203c851); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x1203c857; continue;
 }
 0x1203c855 => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x1203c857; continue;
 }
 0x1203c857 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1203c870; continue; }
  pc = 0x1203c85b; continue;
 }
 0x1203c85b => {
  cpu.push(0x1203c860); f_1203c510(cpu);
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1203c862; continue;
 }
 0x1203c862 => {
  cpu.push(0x1203c867); f_1203c507(cpu);
  { let v: u32 = 0x9u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.or32(cpu.esi, 0xffffffffu32); cpu.esi = v; }
  pc = 0x1203c870; continue;
 }
 0x1203c870 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1203c876); f_1203c7d8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x1203c889; continue;
 }
 0x1203c87b => {
  cpu.push(0x1203c880); f_1203c507(cpu);
  { let v: u32 = 0x9u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x1203c889; continue;
 }
 0x1203c889 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203c88d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203c88d); }
 let mut pc: u32 = 0x1203c88d;
 loop { match pc {
 0x1203c88d => {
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
  if cpu.zf { pc = 0x1203c8b3; continue; }
  pc = 0x1203c8aa; continue;
 }
 0x1203c8aa => {
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0x10u8; cpu.w8(0xffffffffu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203c8be; continue;
 }
 0x1203c8b3 => {
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0xffffffffu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x1u32; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203c8be; continue;
 }
 0x1203c8be => {
  { let v: u32 = 0x8000u32; cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.ecx); }
  if !cpu.zf { pc = 0x1203c8d8; continue; }
  pc = 0x1203c8c7; continue;
 }
 0x1203c8c7 => {
  { cpu.and8(((cpu.ecx >> 8) as u8), 0x40u8); }
  if !cpu.zf { pc = 0x1203c8d4; continue; }
  pc = 0x1203c8cc; continue;
 }
 0x1203c8cc => {
  { cpu.sub32(cpu.r32(0x1219e99cu32), cpu.eax); }
  if cpu.zf { pc = 0x1203c8d8; continue; }
  pc = 0x1203c8d4; continue;
 }
 0x1203c8d4 => {
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)) | 0x80u8; cpu.w8(0xffffffffu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203c8d8; continue;
 }
 0x1203c8d8 => {
  { let v = 0x3u32; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.eax & cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.ebx); cpu.eax = v; }
  if cpu.zf { pc = 0x1203c8ff; continue; }
  pc = 0x1203c8e3; continue;
 }
 0x1203c8e3 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x1203c8f6; continue; }
  pc = 0x1203c8e6; continue;
 }
 0x1203c8e6 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x1203c991; continue; }
  pc = 0x1203c8ed; continue;
 }
 0x1203c8ed => {
  { let v: u32 = 0xc0000000u32; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203c906; continue;
 }
 0x1203c8f6 => {
  { let v: u32 = 0x40000000u32; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203c906; continue;
 }
 0x1203c8ff => {
  { let v: u32 = 0x80000000u32; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203c906; continue;
 }
 0x1203c906 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x10u32); }
  if cpu.zf { pc = 0x1203c934; continue; }
  pc = 0x1203c90e; continue;
 }
 0x1203c90e => {
  { cpu.sub32(cpu.eax, 0x20u32); }
  if cpu.zf { pc = 0x1203c92b; continue; }
  pc = 0x1203c913; continue;
 }
 0x1203c913 => {
  { cpu.sub32(cpu.eax, 0x30u32); }
  if cpu.zf { pc = 0x1203c922; continue; }
  pc = 0x1203c918; continue;
 }
 0x1203c918 => {
  { cpu.sub32(cpu.eax, 0x40u32); }
  if !cpu.zf { pc = 0x1203c991; continue; }
  pc = 0x1203c91d; continue;
 }
 0x1203c91d => {
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203c937; continue;
 }
 0x1203c922 => {
  { let v: u32 = 0x2u32; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203c937; continue;
 }
 0x1203c92b => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203c937; continue;
 }
 0x1203c934 => {
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203c937; continue;
 }
 0x1203c937 => {
  { let v: u32 = 0x700u32; cpu.edx = v; }
  { let v: u32 = 0x400u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx & cpu.edx; cpu.ecx = v; }
  { let v: u32 = 0x100u32; cpu.edi = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1203c97d; continue; }
  pc = 0x1203c94c; continue;
 }
 0x1203c94c => {
  if cpu.zf { pc = 0x1203c978; continue; }
  pc = 0x1203c94e; continue;
 }
 0x1203c94e => {
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x1203c978; continue; }
  pc = 0x1203c952; continue;
 }
 0x1203c952 => {
  { cpu.sub32(cpu.ecx, cpu.edi); }
  if cpu.zf { pc = 0x1203c96f; continue; }
  pc = 0x1203c956; continue;
 }
 0x1203c956 => {
  { cpu.sub32(cpu.ecx, 0x200u32); }
  if cpu.zf { pc = 0x1203c9ab; continue; }
  pc = 0x1203c95e; continue;
 }
 0x1203c95e => {
  { cpu.sub32(cpu.ecx, 0x300u32); }
  if !cpu.zf { pc = 0x1203c991; continue; }
  pc = 0x1203c966; continue;
 }
 0x1203c966 => {
  { let v: u32 = 0x2u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203c9bb; continue;
 }
 0x1203c96f => {
  { let v: u32 = 0x4u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203c9bb; continue;
 }
 0x1203c978 => {
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203c9bb; continue;
 }
 0x1203c97d => {
  { cpu.sub32(cpu.ecx, 0x500u32); }
  if cpu.zf { pc = 0x1203c9b4; continue; }
  pc = 0x1203c985; continue;
 }
 0x1203c985 => {
  { cpu.sub32(cpu.ecx, 0x600u32); }
  if cpu.zf { pc = 0x1203c9ab; continue; }
  pc = 0x1203c98d; continue;
 }
 0x1203c98d => {
  { cpu.sub32(cpu.ecx, cpu.edx); }
  if cpu.zf { pc = 0x1203c9b4; continue; }
  pc = 0x1203c991; continue;
 }
 0x1203c991 => {
  cpu.push(0x1203c996); f_1203c507(cpu);
  { let v: u32 = 0x16u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x1203c9a1); f_1203c510(cpu);
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x1203cb57; continue;
 }
 0x1203c9ab => {
  { let v: u32 = 0x5u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203c9bb; continue;
 }
 0x1203c9b4 => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203c9bb; continue;
 }
 0x1203c9bb => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x80u32; cpu.esi = v; }
  { cpu.and32(cpu.edi, cpu.eax); }
  if cpu.zf { pc = 0x1203c9da; continue; }
  pc = 0x1203c9c7; continue;
 }
 0x1203c9c7 => {
  { let v: u32 = cpu.r32(0x1219e714u32); cpu.ecx = v; }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.and8((cpu.ecx as u8), 0x80u8); }
  if !cpu.zf { pc = 0x1203c9da; continue; }
  pc = 0x1203c9d7; continue;
 }
 0x1203c9d7 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x1203c9da; continue;
 }
 0x1203c9da => {
  { cpu.and8((cpu.eax as u8), 0x40u8); }
  if cpu.zf { pc = 0x1203c9e8; continue; }
  pc = 0x1203c9de; continue;
 }
 0x1203c9de => {
  { let v: u32 = cpu.esi | 0x4000000u32; cpu.esi = v; }
  { let v: u8 = cpu.r8(0xfffffff6u32.wrapping_add(cpu.ebp)) | 0x1u8; cpu.w8(0xfffffff6u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203c9e8; continue;
 }
 0x1203c9e8 => {
  { cpu.and8(((cpu.eax >> 8) as u8), 0x10u8); }
  if cpu.zf { pc = 0x1203c9ef; continue; }
  pc = 0x1203c9ed; continue;
 }
 0x1203c9ed => {
  { let v: u32 = cpu.esi | cpu.edi; cpu.esi = v; }
  pc = 0x1203c9ef; continue;
 }
 0x1203c9ef => {
  { cpu.and8((cpu.eax as u8), 0x20u8); }
  if cpu.zf { pc = 0x1203c9fb; continue; }
  pc = 0x1203c9f3; continue;
 }
 0x1203c9f3 => {
  { let v: u32 = cpu.esi | 0x8000000u32; cpu.esi = v; }
  pc = 0x1203ca05; continue;
 }
 0x1203c9fb => {
  { cpu.and8((cpu.eax as u8), 0x10u8); }
  if cpu.zf { pc = 0x1203ca05; continue; }
  pc = 0x1203c9ff; continue;
 }
 0x1203c9ff => {
  { let v: u32 = cpu.esi | 0x10000000u32; cpu.esi = v; }
  pc = 0x1203ca05; continue;
 }
 0x1203ca05 => {
  cpu.push(0x1203ca0a); f_1203c519(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.edi | 0xffffffffu32; cpu.edi = v; }
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if !cpu.zf { pc = 0x1203ca2d; continue; }
  pc = 0x1203ca13; continue;
 }
 0x1203ca13 => {
  cpu.push(0x1203ca18); f_1203c507(cpu);
  { let v: u32 = 0x18u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x1203ca23); f_1203c510(cpu);
  { let v: u32 = cpu.and32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x0u32); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x1203cb57; continue;
 }
 0x1203ca2d => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x120410d8u32); cpu.push(0x1203ca46); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if !cpu.zf { pc = 0x1203ca60; continue; }
  pc = 0x1203ca4c; continue;
 }
 0x1203ca4c => {
  let t = cpu.r32(0x12041040u32); cpu.push(0x1203ca52); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203ca58); f_1203c494(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  pc = 0x1203cb4e; continue;
 }
 0x1203ca60 => {
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x1204109cu32); cpu.push(0x1203ca67); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1203ca74; continue; }
  pc = 0x1203ca6b; continue;
 }
 0x1203ca6b => {
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x1204106cu32); cpu.push(0x1203ca72); cpu.call(t);
  pc = 0x1203ca4c; continue;
 }
 0x1203ca74 => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x1203ca7f; continue; }
  pc = 0x1203ca79; continue;
 }
 0x1203ca79 => {
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)) | 0x40u8; cpu.w8(0xffffffffu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203ca88; continue;
 }
 0x1203ca7f => {
  { cpu.sub32(cpu.eax, 0x3u32); }
  if !cpu.zf { pc = 0x1203ca88; continue; }
  pc = 0x1203ca84; continue;
 }
 0x1203ca84 => {
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)) | 0x8u8; cpu.w8(0xffffffffu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203ca88; continue;
 }
 0x1203ca88 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1203ca8f); f_1203c63c(cpu);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 5u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = 0x123509e0u32.wrapping_add(cpu.eax.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8) | 0x1u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xbu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 2u32); cpu.esi = v; }
  { let v: u8 = cpu.and8(cpu.r8(0xbu32.wrapping_add(cpu.ebp)), 0x48u8); cpu.w8(0xbu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  if !cpu.zf { pc = 0x1203cb35; continue; }
  pc = 0x1203cabd; continue;
 }
 0x1203cabd => {
  { cpu.and8((cpu.ecx as u8), 0x80u8); }
  if cpu.zf { pc = 0x1203cb35; continue; }
  pc = 0x1203cac2; continue;
 }
 0x1203cac2 => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.ebp)), 0x2u8); }
  if cpu.zf { pc = 0x1203cb35; continue; }
  pc = 0x1203cac8; continue;
 }
 0x1203cac8 => {
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1203cad2); f_1203b6ea(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x1203caf6; continue; }
  pc = 0x1203cadd; continue;
 }
 0x1203cadd => {
  cpu.push(0x1203cae2); f_1203c510(cpu);
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x83u32); }
  if cpu.zf { pc = 0x1203cb35; continue; }
  pc = 0x1203caea; continue;
 }
 0x1203caea => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1203caf0); f_120384cb(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.or32(cpu.esi, 0xffffffffu32); cpu.esi = v; }
  pc = 0x1203cb4e; continue;
 }
 0x1203caf6 => {
  { let v: u8 = cpu.r8(0x13u32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0x13u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x13u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1203cb06); f_1203e738(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1203cb23; continue; }
  pc = 0x1203cb0d; continue;
 }
 0x1203cb0d => {
  { cpu.sub8(cpu.r8(0x13u32.wrapping_add(cpu.ebp)), 0x1au8); }
  if !cpu.zf { pc = 0x1203cb23; continue; }
  pc = 0x1203cb13; continue;
 }
 0x1203cb13 => {
  { let v = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1203cb1c); f_1203ebad(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x1203caea; continue; }
  pc = 0x1203cb23; continue;
 }
 0x1203cb23 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1203cb2d); f_1203b6ea(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x1203caea; continue; }
  pc = 0x1203cb35; continue;
 }
 0x1203cb35 => {
  { cpu.sub8(cpu.r8(0xbu32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x1203cb4c; continue; }
  pc = 0x1203cb3b; continue;
 }
 0x1203cb3b => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.ebp)), 0x8u8); }
  if cpu.zf { pc = 0x1203cb4c; continue; }
  pc = 0x1203cb41; continue;
 }
 0x1203cb41 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u8 = cpu.or8(cpu.r8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))), 0x20u8); cpu.w8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  pc = 0x1203cb4c; continue;
 }
 0x1203cb4c => {
  { let v: u32 = cpu.ebx; cpu.esi = v; }
  pc = 0x1203cb4e; continue;
 }
 0x1203cb4e => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1203cb54); f_1203c7d8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x1203cb57; continue;
 }
 0x1203cb57 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203cc1a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203cc1a); }
 let mut pc: u32 = 0x1203cc1a;
 loop { match pc {
 0x1203cc1a => {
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
  if cpu.zf { pc = 0x1203cc5f; continue; }
  pc = 0x1203cc34; continue;
 }
 0x1203cc34 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x1203cc5b; continue; }
  pc = 0x1203cc37; continue;
 }
 0x1203cc37 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x1203cc57; continue; }
  pc = 0x1203cc3a; continue;
 }
 0x1203cc3a => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x1203cc53; continue; }
  pc = 0x1203cc3d; continue;
 }
 0x1203cc3d => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x1203cc5f; continue; }
  pc = 0x1203cc40; continue;
 }
 0x1203cc40 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x1203cc4b; continue; }
  pc = 0x1203cc44; continue;
 }
 0x1203cc44 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x1203ccb5; continue; }
  pc = 0x1203cc47; continue;
 }
 0x1203cc47 => {
  { let v = 0x10u32; cpu.push(v); }
  pc = 0x1203cc61; continue;
 }
 0x1203cc4b => {
  { let v: u32 = 0x1u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x1203ccb5; continue;
 }
 0x1203cc53 => {
  { let v = 0x12u32; cpu.push(v); }
  pc = 0x1203cc61; continue;
 }
 0x1203cc57 => {
  { let v = 0x11u32; cpu.push(v); }
  pc = 0x1203cc61; continue;
 }
 0x1203cc5b => {
  { let v = 0x4u32; cpu.push(v); }
  pc = 0x1203cc61; continue;
 }
 0x1203cc5f => {
  { let v = 0x8u32; cpu.push(v); }
  pc = 0x1203cc61; continue;
 }
 0x1203cc61 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1203cc6d); f_1203f164(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1203ccb5; continue; }
  pc = 0x1203cc74; continue;
 }
 0x1203cc74 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x10u32); }
  if cpu.zf { pc = 0x1203cc8c; continue; }
  pc = 0x1203cc7c; continue;
 }
 0x1203cc7c => {
  { cpu.sub32(cpu.eax, 0x16u32); }
  if cpu.zf { pc = 0x1203cc8c; continue; }
  pc = 0x1203cc81; continue;
 }
 0x1203cc81 => {
  { cpu.sub32(cpu.eax, 0x1du32); }
  if cpu.zf { pc = 0x1203cc8c; continue; }
  pc = 0x1203cc86; continue;
 }
 0x1203cc86 => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)) & 0xfffffffeu32; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203cc9e; continue;
 }
 0x1203cc8c => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.rf64(0x10u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v: u32 = cpu.ecx & 0xffffffe3u32; cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf64(0xffffffd0u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = cpu.ecx | 0x3u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203cc9e; continue;
 }
 0x1203cc9e => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffa8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203ccb2); f_1203eeb1(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  pc = 0x1203ccb5; continue;
 }
 0x1203ccb5 => {
  { let v = 0xffffu32; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1203ccc2); f_1203f3c3(cpu);
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), 0x8u32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x1203ccdd; continue; }
  pc = 0x1203ccc9; continue;
 }
 0x1203ccc9 => {
  { cpu.sub32(cpu.r32(0x1204bb38u32), 0x0u32); }
  if !cpu.zf { pc = 0x1203ccdd; continue; }
  pc = 0x1203ccd2; continue;
 }
 0x1203ccd2 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1203ccd8); f_1203f3a3(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x1203cce5; continue; }
  pc = 0x1203ccdd; continue;
 }
 0x1203ccdd => {
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x1203cce4); f_1203f37b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1203cce5; continue;
 }
 0x1203cce5 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203ccf0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203ccf0); }
 let mut pc: u32 = 0x1203ccf0;
 loop { match pc {
 0x1203ccf0 => {
  { let v = cpu.rf80(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.rf80(0x4u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  pc = 0x1203ccf8; continue;
 }
 0x1203ccf8 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.eax); cpu.eax = v; }
  if !cpu.cf { pc = 0x1203cd8a; continue; }
  pc = 0x1203cd04; continue;
 }
 0x1203cd04 => {
  { let v: u32 = cpu.eax ^ 0xe000000u32; cpu.eax = v; }
  { cpu.and32(cpu.eax, 0xe000000u32); }
  if cpu.zf { pc = 0x1203cd13; continue; }
  pc = 0x1203cd10; continue;
 }
 0x1203cd10 => {
  { let v = cpu.st(1) / cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203cd13 => {
  { let v: u32 = cpu.shr32(cpu.eax, 28u32); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x1204b6e0u32.wrapping_add(cpu.eax)), 0x0u8); }
  if !cpu.zf { pc = 0x1203cd22; continue; }
  pc = 0x1203cd1f; continue;
 }
 0x1203cd1f => {
  { let v = cpu.st(1) / cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203cd22 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0x7fffu32); cpu.eax = v; }
  if cpu.zf { pc = 0x1203cd94; continue; }
  pc = 0x1203cd2d; continue;
 }
 0x1203cd2d => {
  { cpu.sub32(cpu.eax, 0x7fffu32); }
  if cpu.zf { pc = 0x1203cd94; continue; }
  pc = 0x1203cd34; continue;
 }
 0x1203cd34 => {
  { let v = cpu.fpu_control; cpu.w16(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax | 0x33fu32; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xf3ffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { cpu.fpu_control = cpu.r16(0x20u32.wrapping_add(cpu.esp)); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x7fffu32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.zf { pc = 0x1203cd73; continue; }
  pc = 0x1203cd5c; continue;
 }
 0x1203cd5c => {
  { let v = cpu.st(0) * cpu.rf32(0x1204b6f0u32); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0) * cpu.rf32(0x1204b6f0u32); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { cpu.fpu_control = cpu.r16(0x1cu32.wrapping_add(cpu.esp)); }
  { let v = cpu.st(1) / cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203cd73 => {
  { let v = cpu.st(0) * cpu.rf32(0x1204b6f4u32); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0) * cpu.rf32(0x1204b6f4u32); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { cpu.fpu_control = cpu.r16(0x1cu32.wrapping_add(cpu.esp)); }
  { let v = cpu.st(1) / cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203cd8a => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.r32(0x8u32.wrapping_add(cpu.esp))); cpu.eax = v; }
  if !cpu.zf { pc = 0x1203cd97; continue; }
  pc = 0x1203cd94; continue;
 }
 0x1203cd94 => {
  { let v = cpu.st(1) / cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203cd97 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0x7fffu32); cpu.eax = v; }
  if !cpu.zf { pc = 0x1203cd94; continue; }
  pc = 0x1203cda2; continue;
 }
 0x1203cda2 => {
  { let v = cpu.fpu_control; cpu.w16(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax | 0x33fu32; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xf3ffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { cpu.fpu_control = cpu.r16(0x20u32.wrapping_add(cpu.esp)); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0x7fffu32); cpu.eax = v; }
  if cpu.zf { pc = 0x1203cdd8; continue; }
  pc = 0x1203cdc7; continue;
 }
 0x1203cdc7 => {
  { cpu.sub32(cpu.eax, 0x7fffu32); }
  if cpu.zf { pc = 0x1203ce00; continue; }
  pc = 0x1203cdce; continue;
 }
 0x1203cdce => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.eax); cpu.eax = v; }
  if !cpu.cf { pc = 0x1203ce00; continue; }
  pc = 0x1203cdd6; continue;
 }
 0x1203cdd6 => {
  pc = 0x1203cde0; continue;
 }
 0x1203cdd8 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.eax); cpu.eax = v; }
  if cpu.cf { pc = 0x1203ce00; continue; }
  pc = 0x1203cde0; continue;
 }
 0x1203cde0 => {
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1204b6f8u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf80(0x4u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf80(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  {  }
  { cpu.fpu_control = cpu.r16(0x1cu32.wrapping_add(cpu.esp)); }
  pc = 0x1203ccf8; continue;
 }
 0x1203ce00 => {
  { cpu.fpu_control = cpu.r16(0x1cu32.wrapping_add(cpu.esp)); }
  { let v = cpu.st(1) / cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203ce14(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203ce14); }
 let mut pc: u32 = 0x1203ce14;
 loop { match pc {
 0x1203ce14 => {
  { let v = cpu.st(0) / cpu.st(0); cpu.set_st(0, v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203ce1a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203ce1a); }
 let mut pc: u32 = 0x1203ce1a;
 loop { match pc {
 0x1203ce1a => {
  { let v: u32 = cpu.esp.wrapping_add(0x2cu32); cpu.esp = v; }
  cpu.unimplemented(0x1203ce1d, "Int");
  { let v = cpu.st(0) / cpu.st(0); cpu.set_st(0, v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203ce25(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203ce25); }
 let mut pc: u32 = 0x1203ce25;
 loop { match pc {
 0x1203ce25 => {
  { let v: u32 = cpu.esp.wrapping_add(0x2cu32); cpu.esp = v; }
  cpu.unimplemented(0x1203ce28, "Int");
  { let v = cpu.st(0) / cpu.st(0); cpu.set_st(0, v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203ce30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203ce30); }
 let mut pc: u32 = 0x1203ce30;
 loop { match pc {
 0x1203ce30 => {
  { let v = cpu.st(0) / cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203ce36(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203ce36); }
 let mut pc: u32 = 0x1203ce36;
 loop { match pc {
 0x1203ce36 => {
  { let v = cpu.st(0) / cpu.st(0); cpu.set_st(0, v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203ce3c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203ce3c); }
 let mut pc: u32 = 0x1203ce3c;
 loop { match pc {
 0x1203ce3c => {
  { let v = cpu.st(0) / cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203ce42(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203ce42); }
 let mut pc: u32 = 0x1203ce42;
 loop { match pc {
 0x1203ce42 => {
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1203ce54); f_1203ccf0(cpu);
  { let v = cpu.rf80(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203ce5e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203ce5e); }
 let mut pc: u32 = 0x1203ce5e;
 loop { match pc {
 0x1203ce5e => {
  { let v: u32 = cpu.esp.wrapping_add(0x2cu32); cpu.esp = v; }
  cpu.unimplemented(0x1203ce61, "Int");
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1203ce6f); f_1203ccf0(cpu);
  { let v = cpu.rf80(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203ce79(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203ce79); }
 let mut pc: u32 = 0x1203ce79;
 loop { match pc {
 0x1203ce79 => {
  { let v: u32 = cpu.esp.wrapping_add(0x2cu32); cpu.esp = v; }
  cpu.unimplemented(0x1203ce7c, "Int");
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1203ce92); f_1203ccf0(cpu);
  { let v = cpu.rf80(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203ce9a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203ce9a); }
 let mut pc: u32 = 0x1203ce9a;
 loop { match pc {
 0x1203ce9a => {
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1203cea6); f_1203ccf0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203ceaa(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203ceaa); }
 let mut pc: u32 = 0x1203ceaa;
 loop { match pc {
 0x1203ceaa => {
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1203ceb6); f_1203ccf0(cpu);
  { let v = cpu.rf80(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203cebe(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203cebe); }
 let mut pc: u32 = 0x1203cebe;
 loop { match pc {
 0x1203cebe => {
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1203ceca); f_1203ccf0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203cece(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203cece); }
 let mut pc: u32 = 0x1203cece;
 loop { match pc {
 0x1203cece => {
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1203cee2); f_1203ccf0(cpu);
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.rf80(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(2); cpu.set_st(0, b); cpu.set_st(2, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203ceee(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203ceee); }
 let mut pc: u32 = 0x1203ceee;
 loop { match pc {
 0x1203ceee => {
  { let v: u32 = cpu.esp.wrapping_add(0x2cu32); cpu.esp = v; }
  cpu.unimplemented(0x1203cef1, "Int");
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1203cf01); f_1203ccf0(cpu);
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.rf80(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(2); cpu.set_st(0, b); cpu.set_st(2, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203cf0d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203cf0d); }
 let mut pc: u32 = 0x1203cf0d;
 loop { match pc {
 0x1203cf0d => {
  { let v: u32 = cpu.esp.wrapping_add(0x2cu32); cpu.esp = v; }
  cpu.unimplemented(0x1203cf10, "Int");
  { let a = cpu.st(0); let b = cpu.st(2); cpu.set_st(0, b); cpu.set_st(2, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1203cf28); f_1203ccf0(cpu);
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.rf80(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203cf32(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203cf32); }
 let mut pc: u32 = 0x1203cf32;
 loop { match pc {
 0x1203cf32 => {
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1203cf40); f_1203ccf0(cpu);
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203cf46(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203cf46); }
 let mut pc: u32 = 0x1203cf46;
 loop { match pc {
 0x1203cf46 => {
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1203cf54); f_1203ccf0(cpu);
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.rf80(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203cf5e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203cf5e); }
 let mut pc: u32 = 0x1203cf5e;
 loop { match pc {
 0x1203cf5e => {
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1203cf6c); f_1203ccf0(cpu);
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203cf72(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203cf72); }
 let mut pc: u32 = 0x1203cf72;
 loop { match pc {
 0x1203cf72 => {
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(2); cpu.set_st(0, b); cpu.set_st(2, a); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1203cf86); f_1203ccf0(cpu);
  { let a = cpu.st(0); let b = cpu.st(2); cpu.set_st(0, b); cpu.set_st(2, a); }
  { let v = cpu.rf80(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(3); cpu.set_st(0, b); cpu.set_st(3, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203cf92(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203cf92); }
 let mut pc: u32 = 0x1203cf92;
 loop { match pc {
 0x1203cf92 => {
  { let v: u32 = cpu.esp.wrapping_add(0x2cu32); cpu.esp = v; }
  cpu.unimplemented(0x1203cf95, "Int");
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(2); cpu.set_st(0, b); cpu.set_st(2, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1203cfa5); f_1203ccf0(cpu);
  { let a = cpu.st(0); let b = cpu.st(2); cpu.set_st(0, b); cpu.set_st(2, a); }
  { let v = cpu.rf80(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(3); cpu.set_st(0, b); cpu.set_st(3, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203cfb1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203cfb1); }
 let mut pc: u32 = 0x1203cfb1;
 loop { match pc {
 0x1203cfb1 => {
  { let v: u32 = cpu.esp.wrapping_add(0x2cu32); cpu.esp = v; }
  cpu.unimplemented(0x1203cfb4, "Int");
  { let a = cpu.st(0); let b = cpu.st(3); cpu.set_st(0, b); cpu.set_st(3, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(2); cpu.set_st(0, b); cpu.set_st(2, a); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1203cfcc); f_1203ccf0(cpu);
  { let a = cpu.st(0); let b = cpu.st(2); cpu.set_st(0, b); cpu.set_st(2, a); }
  { let v = cpu.rf80(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203cfd6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203cfd6); }
 let mut pc: u32 = 0x1203cfd6;
 loop { match pc {
 0x1203cfd6 => {
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(2); cpu.set_st(0, b); cpu.set_st(2, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1203cfe4); f_1203ccf0(cpu);
  { let a = cpu.st(0); let b = cpu.st(2); cpu.set_st(0, b); cpu.set_st(2, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203cfea(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203cfea); }
 let mut pc: u32 = 0x1203cfea;
 loop { match pc {
 0x1203cfea => {
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(2); cpu.set_st(0, b); cpu.set_st(2, a); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1203cff8); f_1203ccf0(cpu);
  { let a = cpu.st(0); let b = cpu.st(2); cpu.set_st(0, b); cpu.set_st(2, a); }
  { let v = cpu.rf80(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203d002(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203d002); }
 let mut pc: u32 = 0x1203d002;
 loop { match pc {
 0x1203d002 => {
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(2); cpu.set_st(0, b); cpu.set_st(2, a); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1203d010); f_1203ccf0(cpu);
  { let a = cpu.st(0); let b = cpu.st(2); cpu.set_st(0, b); cpu.set_st(2, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203d016(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203d016); }
 let mut pc: u32 = 0x1203d016;
 loop { match pc {
 0x1203d016 => {
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(3); cpu.set_st(0, b); cpu.set_st(3, a); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1203d02a); f_1203ccf0(cpu);
  { let a = cpu.st(0); let b = cpu.st(3); cpu.set_st(0, b); cpu.set_st(3, a); }
  { let v = cpu.rf80(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(4); cpu.set_st(0, b); cpu.set_st(4, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203d036(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203d036); }
 let mut pc: u32 = 0x1203d036;
 loop { match pc {
 0x1203d036 => {
  { let v: u32 = cpu.esp.wrapping_add(0x2cu32); cpu.esp = v; }
  cpu.unimplemented(0x1203d039, "Int");
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(3); cpu.set_st(0, b); cpu.set_st(3, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1203d049); f_1203ccf0(cpu);
  { let a = cpu.st(0); let b = cpu.st(3); cpu.set_st(0, b); cpu.set_st(3, a); }
  { let v = cpu.rf80(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(4); cpu.set_st(0, b); cpu.set_st(4, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203d055(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203d055); }
 let mut pc: u32 = 0x1203d055;
 loop { match pc {
 0x1203d055 => {
  { let v: u32 = cpu.esp.wrapping_add(0x2cu32); cpu.esp = v; }
  cpu.unimplemented(0x1203d058, "Int");
  { let a = cpu.st(0); let b = cpu.st(4); cpu.set_st(0, b); cpu.set_st(4, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(3); cpu.set_st(0, b); cpu.set_st(3, a); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1203d070); f_1203ccf0(cpu);
  { let a = cpu.st(0); let b = cpu.st(3); cpu.set_st(0, b); cpu.set_st(3, a); }
  { let v = cpu.rf80(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203d07a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203d07a); }
 let mut pc: u32 = 0x1203d07a;
 loop { match pc {
 0x1203d07a => {
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(3); cpu.set_st(0, b); cpu.set_st(3, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1203d088); f_1203ccf0(cpu);
  { let a = cpu.st(0); let b = cpu.st(3); cpu.set_st(0, b); cpu.set_st(3, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203d08e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203d08e); }
 let mut pc: u32 = 0x1203d08e;
 loop { match pc {
 0x1203d08e => {
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(3); cpu.set_st(0, b); cpu.set_st(3, a); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1203d09c); f_1203ccf0(cpu);
  { let a = cpu.st(0); let b = cpu.st(3); cpu.set_st(0, b); cpu.set_st(3, a); }
  { let v = cpu.rf80(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203d0a6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203d0a6); }
 let mut pc: u32 = 0x1203d0a6;
 loop { match pc {
 0x1203d0a6 => {
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(3); cpu.set_st(0, b); cpu.set_st(3, a); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1203d0b4); f_1203ccf0(cpu);
  { let a = cpu.st(0); let b = cpu.st(3); cpu.set_st(0, b); cpu.set_st(3, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203d0ba(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203d0ba); }
 let mut pc: u32 = 0x1203d0ba;
 loop { match pc {
 0x1203d0ba => {
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(4); cpu.set_st(0, b); cpu.set_st(4, a); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1203d0ce); f_1203ccf0(cpu);
  { let a = cpu.st(0); let b = cpu.st(4); cpu.set_st(0, b); cpu.set_st(4, a); }
  { let v = cpu.rf80(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(5); cpu.set_st(0, b); cpu.set_st(5, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203d0da(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203d0da); }
 let mut pc: u32 = 0x1203d0da;
 loop { match pc {
 0x1203d0da => {
  { let v: u32 = cpu.esp.wrapping_add(0x2cu32); cpu.esp = v; }
  cpu.unimplemented(0x1203d0dd, "Int");
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(4); cpu.set_st(0, b); cpu.set_st(4, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1203d0ed); f_1203ccf0(cpu);
  { let a = cpu.st(0); let b = cpu.st(4); cpu.set_st(0, b); cpu.set_st(4, a); }
  { let v = cpu.rf80(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(5); cpu.set_st(0, b); cpu.set_st(5, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203d0f9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203d0f9); }
 let mut pc: u32 = 0x1203d0f9;
 loop { match pc {
 0x1203d0f9 => {
  { let v: u32 = cpu.esp.wrapping_add(0x2cu32); cpu.esp = v; }
  cpu.unimplemented(0x1203d0fc, "Int");
  { let a = cpu.st(0); let b = cpu.st(5); cpu.set_st(0, b); cpu.set_st(5, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(4); cpu.set_st(0, b); cpu.set_st(4, a); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1203d114); f_1203ccf0(cpu);
  { let a = cpu.st(0); let b = cpu.st(4); cpu.set_st(0, b); cpu.set_st(4, a); }
  { let v = cpu.rf80(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203d11e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203d11e); }
 let mut pc: u32 = 0x1203d11e;
 loop { match pc {
 0x1203d11e => {
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(4); cpu.set_st(0, b); cpu.set_st(4, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1203d12c); f_1203ccf0(cpu);
  { let a = cpu.st(0); let b = cpu.st(4); cpu.set_st(0, b); cpu.set_st(4, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203d132(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203d132); }
 let mut pc: u32 = 0x1203d132;
 loop { match pc {
 0x1203d132 => {
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(4); cpu.set_st(0, b); cpu.set_st(4, a); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1203d140); f_1203ccf0(cpu);
  { let a = cpu.st(0); let b = cpu.st(4); cpu.set_st(0, b); cpu.set_st(4, a); }
  { let v = cpu.rf80(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203d14a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203d14a); }
 let mut pc: u32 = 0x1203d14a;
 loop { match pc {
 0x1203d14a => {
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(4); cpu.set_st(0, b); cpu.set_st(4, a); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1203d158); f_1203ccf0(cpu);
  { let a = cpu.st(0); let b = cpu.st(4); cpu.set_st(0, b); cpu.set_st(4, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203d15e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203d15e); }
 let mut pc: u32 = 0x1203d15e;
 loop { match pc {
 0x1203d15e => {
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(5); cpu.set_st(0, b); cpu.set_st(5, a); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1203d172); f_1203ccf0(cpu);
  { let a = cpu.st(0); let b = cpu.st(5); cpu.set_st(0, b); cpu.set_st(5, a); }
  { let v = cpu.rf80(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(6); cpu.set_st(0, b); cpu.set_st(6, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203d17e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203d17e); }
 let mut pc: u32 = 0x1203d17e;
 loop { match pc {
 0x1203d17e => {
  { let v: u32 = cpu.esp.wrapping_add(0x2cu32); cpu.esp = v; }
  cpu.unimplemented(0x1203d181, "Int");
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(5); cpu.set_st(0, b); cpu.set_st(5, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1203d191); f_1203ccf0(cpu);
  { let a = cpu.st(0); let b = cpu.st(5); cpu.set_st(0, b); cpu.set_st(5, a); }
  { let v = cpu.rf80(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(6); cpu.set_st(0, b); cpu.set_st(6, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203d19d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203d19d); }
 let mut pc: u32 = 0x1203d19d;
 loop { match pc {
 0x1203d19d => {
  { let v: u32 = cpu.esp.wrapping_add(0x2cu32); cpu.esp = v; }
  cpu.unimplemented(0x1203d1a0, "Int");
  { let a = cpu.st(0); let b = cpu.st(6); cpu.set_st(0, b); cpu.set_st(6, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(5); cpu.set_st(0, b); cpu.set_st(5, a); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1203d1b8); f_1203ccf0(cpu);
  { let a = cpu.st(0); let b = cpu.st(5); cpu.set_st(0, b); cpu.set_st(5, a); }
  { let v = cpu.rf80(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203d1c2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203d1c2); }
 let mut pc: u32 = 0x1203d1c2;
 loop { match pc {
 0x1203d1c2 => {
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(5); cpu.set_st(0, b); cpu.set_st(5, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1203d1d0); f_1203ccf0(cpu);
  { let a = cpu.st(0); let b = cpu.st(5); cpu.set_st(0, b); cpu.set_st(5, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203d1d6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203d1d6); }
 let mut pc: u32 = 0x1203d1d6;
 loop { match pc {
 0x1203d1d6 => {
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(5); cpu.set_st(0, b); cpu.set_st(5, a); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1203d1e4); f_1203ccf0(cpu);
  { let a = cpu.st(0); let b = cpu.st(5); cpu.set_st(0, b); cpu.set_st(5, a); }
  { let v = cpu.rf80(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203d1ee(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203d1ee); }
 let mut pc: u32 = 0x1203d1ee;
 loop { match pc {
 0x1203d1ee => {
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(5); cpu.set_st(0, b); cpu.set_st(5, a); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1203d1fc); f_1203ccf0(cpu);
  { let a = cpu.st(0); let b = cpu.st(5); cpu.set_st(0, b); cpu.set_st(5, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203d202(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203d202); }
 let mut pc: u32 = 0x1203d202;
 loop { match pc {
 0x1203d202 => {
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(6); cpu.set_st(0, b); cpu.set_st(6, a); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1203d216); f_1203ccf0(cpu);
  { let a = cpu.st(0); let b = cpu.st(6); cpu.set_st(0, b); cpu.set_st(6, a); }
  { let v = cpu.rf80(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(7); cpu.set_st(0, b); cpu.set_st(7, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203d222(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203d222); }
 let mut pc: u32 = 0x1203d222;
 loop { match pc {
 0x1203d222 => {
  { let v: u32 = cpu.esp.wrapping_add(0x2cu32); cpu.esp = v; }
  cpu.unimplemented(0x1203d225, "Int");
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(6); cpu.set_st(0, b); cpu.set_st(6, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1203d235); f_1203ccf0(cpu);
  { let a = cpu.st(0); let b = cpu.st(6); cpu.set_st(0, b); cpu.set_st(6, a); }
  { let v = cpu.rf80(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(7); cpu.set_st(0, b); cpu.set_st(7, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203d241(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203d241); }
 let mut pc: u32 = 0x1203d241;
 loop { match pc {
 0x1203d241 => {
  { let v: u32 = cpu.esp.wrapping_add(0x2cu32); cpu.esp = v; }
  cpu.unimplemented(0x1203d244, "Int");
  { let a = cpu.st(0); let b = cpu.st(7); cpu.set_st(0, b); cpu.set_st(7, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(6); cpu.set_st(0, b); cpu.set_st(6, a); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1203d25c); f_1203ccf0(cpu);
  { let a = cpu.st(0); let b = cpu.st(6); cpu.set_st(0, b); cpu.set_st(6, a); }
  { let v = cpu.rf80(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203d266(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203d266); }
 let mut pc: u32 = 0x1203d266;
 loop { match pc {
 0x1203d266 => {
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(6); cpu.set_st(0, b); cpu.set_st(6, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1203d274); f_1203ccf0(cpu);
  { let a = cpu.st(0); let b = cpu.st(6); cpu.set_st(0, b); cpu.set_st(6, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203d27a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203d27a); }
 let mut pc: u32 = 0x1203d27a;
 loop { match pc {
 0x1203d27a => {
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(6); cpu.set_st(0, b); cpu.set_st(6, a); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1203d288); f_1203ccf0(cpu);
  { let a = cpu.st(0); let b = cpu.st(6); cpu.set_st(0, b); cpu.set_st(6, a); }
  { let v = cpu.rf80(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203d292(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203d292); }
 let mut pc: u32 = 0x1203d292;
 loop { match pc {
 0x1203d292 => {
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(6); cpu.set_st(0, b); cpu.set_st(6, a); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1203d2a0); f_1203ccf0(cpu);
  { let a = cpu.st(0); let b = cpu.st(6); cpu.set_st(0, b); cpu.set_st(6, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203d4e1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203d4e1); }
 let mut pc: u32 = 0x1203d4e1;
 loop { match pc {
 0x1203d4e1 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x2cu32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1203d4f1); f_1203ccf0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203da7b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203da7b); }
 let mut pc: u32 = 0x1203da7b;
 loop { match pc {
 0x1203da7b => {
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
pub fn f_1203dafe(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203dafe); }
 let mut pc: u32 = 0x1203dafe;
 loop { match pc {
 0x1203dafe => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x12041448u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if !cpu.zf { pc = 0x1203db1e; continue; }
  pc = 0x1203db12; continue;
 }
 0x1203db12 => {
  { cpu.fpush(0.0); }
  { let v: u32 = cpu.xor32(cpu.esi, cpu.esi); cpu.esi = v; }
  { let v = cpu.st(0); cpu.wf64(0xfffffff8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  pc = 0x1203dbb4; continue;
 }
 0x1203db1e => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.and16(cpu.r16(0xeu32.wrapping_add(cpu.ebp)), 0x7ff0u16); }
  if !cpu.zf { pc = 0x1203db8d; continue; }
  pc = 0x1203db28; continue;
 }
 0x1203db28 => {
  { cpu.and32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0xfffffu32); }
  if !cpu.zf { pc = 0x1203db36; continue; }
  pc = 0x1203db31; continue;
 }
 0x1203db31 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if cpu.zf { pc = 0x1203db8d; continue; }
  pc = 0x1203db36; continue;
 }
 0x1203db36 => {
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x12041448u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = 0xfffffc03u32; cpu.esi = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if !cpu.cf { pc = 0x1203db4e; continue; }
  pc = 0x1203db49; continue;
 }
 0x1203db49 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x1203db50; continue;
 }
 0x1203db4e => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x1203db50; continue;
 }
 0x1203db50 => {
  { cpu.and8(cpu.r8(0xeu32.wrapping_add(cpu.ebp)), 0x10u8); }
  if !cpu.zf { pc = 0x1203db69; continue; }
  pc = 0x1203db56; continue;
 }
 0x1203db56 => {
  { let v: u32 = cpu.shl32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 1u32); cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { cpu.and8(cpu.r8(0xbu32.wrapping_add(cpu.ebp)), 0x80u8); }
  if cpu.zf { pc = 0x1203db63; continue; }
  pc = 0x1203db5f; continue;
 }
 0x1203db5f => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)) | 0x1u32; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203db63; continue;
 }
 0x1203db63 => {
  { let v: u32 = cpu.shl32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 1u32); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  pc = 0x1203db50; continue;
 }
 0x1203db69 => {
  { let v: u16 = cpu.r16(0xeu32.wrapping_add(cpu.ebp)) & 0xffefu16; cpu.w16(0xeu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.zf { pc = 0x1203db77; continue; }
  pc = 0x1203db73; continue;
 }
 0x1203db73 => {
  { let v: u8 = cpu.r8(0xfu32.wrapping_add(cpu.ebp)) | 0x80u8; cpu.w8(0xfu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203db77; continue;
 }
 0x1203db77 => {
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1203db85); f_1203da7b(cpu);
  { let v = cpu.st(0); cpu.wf64(0xfffffff8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x1203dbb4; continue;
 }
 0x1203db8d => {
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1203db9b); f_1203da7b(cpu);
  { let v: u32 = cpu.r32(0xeu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0xfffffff8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = cpu.shr32(cpu.eax, 4u32); cpu.eax = v; }
  { let v: u16 = (cpu.eax as u16) & 0x7ffu16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.esi = v; }
  { let v: u32 = cpu.sub32(cpu.esi, 0x3feu32); cpu.esi = v; }
  pc = 0x1203dbb4; continue;
 }
 0x1203dbb4 => {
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
pub fn f_1203dc63(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203dc63); }
 let mut pc: u32 = 0x1203dc63;
 loop { match pc {
 0x1203dc63 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x19u32; cpu.push(v); }
  cpu.push(0x1203dc73); f_12038114(cpu);
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1203dc7b); f_1203de10(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub32(cpu.ebx, cpu.r32(0x123507a0u32)); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x1203dc91; continue; }
  pc = 0x1203dc8a; continue;
 }
 0x1203dc8a => {
  { let v: u32 = cpu.xor32(cpu.esi, cpu.esi); cpu.esi = v; }
  pc = 0x1203de01; continue;
 }
 0x1203dc91 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x1203ddef; continue; }
  pc = 0x1203dc99; continue;
 }
 0x1203dc99 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = 0x1204b870u32; cpu.eax = v; }
  pc = 0x1203dca0; continue;
 }
 0x1203dca0 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), cpu.ebx); }
  if cpu.zf { pc = 0x1203dd18; continue; }
  pc = 0x1203dca4; continue;
 }
 0x1203dca4 => {
  { let v: u32 = cpu.eax.wrapping_add(0x30u32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { cpu.sub32(cpu.eax, 0x1204b960u32); }
  if (cpu.sf != cpu.of) { pc = 0x1203dca0; continue; }
  pc = 0x1203dcaf; continue;
 }
 0x1203dcaf => {
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x120410dcu32); cpu.push(0x1203dcba); cpu.call(t);
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if !cpu.zf { pc = 0x1203dde6; continue; }
  pc = 0x1203dcc5; continue;
 }
 0x1203dcc5 => {
  { let v = 0x40u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x123509c4u32) & 0x0u32; cpu.w32(0x123509c4u32, v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x123508c0u32; cpu.edi = v; }
  { cpu.sub32(cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)), cpu.esi); }
  { cpu.stos(4, true); }
  { cpu.stos(1, false); }
  { let v: u32 = cpu.ebx; cpu.w32(0x123507a0u32, v); }
  if (cpu.cf || cpu.zf) { pc = 0x1203ddd3; continue; }
  pc = 0x1203dce8; continue;
 }
 0x1203dce8 => {
  { cpu.sub8(cpu.r8(0xffffffeeu32.wrapping_add(cpu.ebp)), 0x0u8); }
  if cpu.zf { pc = 0x1203ddae; continue; }
  pc = 0x1203dcf2; continue;
 }
 0x1203dcf2 => {
  { let v: u32 = 0xffffffefu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x1203dcf5; continue;
 }
 0x1203dcf5 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x1203ddae; continue; }
  pc = 0x1203dcff; continue;
 }
 0x1203dcff => {
  { let v: u32 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ecx)) as u32; cpu.eax = v; }
  { let v: u32 = (cpu.edx as u8) as u32; cpu.edx = v; }
  pc = 0x1203dd06; continue;
 }
 0x1203dd06 => {
  { cpu.sub32(cpu.eax, cpu.edx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1203dda2; continue; }
  pc = 0x1203dd0e; continue;
 }
 0x1203dd0e => {
  { let v: u8 = cpu.r8(0x123508c1u32.wrapping_add(cpu.eax)) | 0x4u8; cpu.w8(0x123508c1u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x1203dd06; continue;
 }
 0x1203dd18 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = 0x40u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x123508c0u32; cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.edx.wrapping_mul(2)); cpu.esi = v; }
  { cpu.stos(4, true); }
  { let v: u32 = cpu.shl32(cpu.esi, 4u32); cpu.esi = v; }
  { cpu.stos(1, false); }
  { let v: u32 = 0x1204b880u32.wrapping_add(cpu.esi); cpu.ebx = v; }
  pc = 0x1203dd35; continue;
 }
 0x1203dd35 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ebx)), 0x0u8); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  if cpu.zf { pc = 0x1203dd68; continue; }
  pc = 0x1203dd3c; continue;
 }
 0x1203dd3c => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x1203dd68; continue; }
  pc = 0x1203dd43; continue;
 }
 0x1203dd43 => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)) as u32; cpu.eax = v; }
  { let v: u32 = (cpu.edx as u8) as u32; cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1203dd61; continue; }
  pc = 0x1203dd4d; continue;
 }
 0x1203dd4d => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x1204b868u32.wrapping_add(cpu.edx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  pc = 0x1203dd56; continue;
 }
 0x1203dd56 => {
  { let v: u8 = cpu.r8(0x123508c1u32.wrapping_add(cpu.eax)) | (cpu.edx as u8); cpu.w8(0x123508c1u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if (cpu.cf || cpu.zf) { pc = 0x1203dd56; continue; }
  pc = 0x1203dd61; continue;
 }
 0x1203dd61 => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), 0x0u8); }
  if !cpu.zf { pc = 0x1203dd3c; continue; }
  pc = 0x1203dd68; continue;
 }
 0x1203dd68 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx.wrapping_add(0x8u32); cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x4u32); }
  if cpu.cf { pc = 0x1203dd35; continue; }
  pc = 0x1203dd74; continue;
 }
 0x1203dd74 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x123507bcu32, v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x123507a0u32, v); }
  cpu.push(0x1203dd8c); f_1203de5a(cpu);
  { let v: u32 = 0x1204b874u32.wrapping_add(cpu.esi); cpu.esi = v; }
  { let v: u32 = 0x123507b0u32; cpu.edi = v; }
  { cpu.movs(4, false); }
  { cpu.movs(4, false); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x123509c4u32, v); }
  { cpu.movs(4, false); }
  pc = 0x1203ddf4; continue;
 }
 0x1203dda2 => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub8(cpu.r8(0xffffffffu32.wrapping_add(cpu.ecx)), 0x0u8); }
  if !cpu.zf { pc = 0x1203dcf5; continue; }
  pc = 0x1203ddae; continue;
 }
 0x1203ddae => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x1203ddb0; continue;
 }
 0x1203ddb0 => {
  { let v: u8 = cpu.r8(0x123508c1u32.wrapping_add(cpu.eax)) | 0x8u8; cpu.w8(0x123508c1u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffu32); }
  if cpu.cf { pc = 0x1203ddb0; continue; }
  pc = 0x1203ddbf; continue;
 }
 0x1203ddbf => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1203ddc5); f_1203de5a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x123509c4u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0x123507bcu32, v); }
  pc = 0x1203ddda; continue;
 }
 0x1203ddd3 => {
  { let v: u32 = cpu.r32(0x123507bcu32) & 0x0u32; cpu.w32(0x123507bcu32, v); }
  pc = 0x1203ddda; continue;
 }
 0x1203ddda => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x123507b0u32; cpu.edi = v; }
  { cpu.stos(4, false); }
  { cpu.stos(4, false); }
  { cpu.stos(4, false); }
  pc = 0x1203ddf4; continue;
 }
 0x1203dde6 => {
  { cpu.sub32(cpu.r32(0x1219e978u32), 0x0u32); }
  if cpu.zf { pc = 0x1203ddfe; continue; }
  pc = 0x1203ddef; continue;
 }
 0x1203ddef => {
  cpu.push(0x1203ddf4); f_1203de8d(cpu);
  pc = 0x1203ddf4; continue;
 }
 0x1203ddf4 => {
  cpu.push(0x1203ddf9); f_1203deb6(cpu);
  pc = 0x1203dc8a; continue;
 }
 0x1203ddfe => {
  { let v: u32 = cpu.or32(cpu.esi, 0xffffffffu32); cpu.esi = v; }
  pc = 0x1203de01; continue;
 }
 0x1203de01 => {
  { let v = 0x19u32; cpu.push(v); }
  cpu.push(0x1203de08); f_12038175(cpu);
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
pub fn f_1203de10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203de10); }
 let mut pc: u32 = 0x1203de10;
 loop { match pc {
 0x1203de10 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1219e978u32) & 0x0u32; cpu.w32(0x1219e978u32, v); }
  { cpu.sub32(cpu.eax, 0xfffffffeu32); }
  if !cpu.zf { pc = 0x1203de30; continue; }
  pc = 0x1203de20; continue;
 }
 0x1203de20 => {
  { let v: u32 = 0x1u32; cpu.w32(0x1219e978u32, v); }
  pc = cpu.r32(0x120410e4u32); continue;
 }
 0x1203de30 => {
  { cpu.sub32(cpu.eax, 0xfffffffdu32); }
  if !cpu.zf { pc = 0x1203de45; continue; }
  pc = 0x1203de35; continue;
 }
 0x1203de35 => {
  { let v: u32 = 0x1u32; cpu.w32(0x1219e978u32, v); }
  pc = cpu.r32(0x120410e0u32); continue;
 }
 0x1203de45 => {
  { cpu.sub32(cpu.eax, 0xfffffffcu32); }
  if !cpu.zf { pc = 0x1203de59; continue; }
  pc = 0x1203de4a; continue;
 }
 0x1203de4a => {
  { let v: u32 = cpu.r32(0x1219e7ecu32); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x1219e978u32, v); }
  pc = 0x1203de59; continue;
 }
 0x1203de59 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203de5a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203de5a); }
 let mut pc: u32 = 0x1203de5a;
 loop { match pc {
 0x1203de5a => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, 0x3a4u32); cpu.eax = v; }
  if cpu.zf { pc = 0x1203de87; continue; }
  pc = 0x1203de65; continue;
 }
 0x1203de65 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x4u32); cpu.eax = v; }
  if cpu.zf { pc = 0x1203de81; continue; }
  pc = 0x1203de6a; continue;
 }
 0x1203de6a => {
  { let v: u32 = cpu.sub32(cpu.eax, 0xdu32); cpu.eax = v; }
  if cpu.zf { pc = 0x1203de7b; continue; }
  pc = 0x1203de6f; continue;
 }
 0x1203de6f => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x1203de75; continue; }
  pc = 0x1203de72; continue;
 }
 0x1203de72 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203de75 => {
  { let v: u32 = 0x404u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203de7b => {
  { let v: u32 = 0x412u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203de81 => {
  { let v: u32 = 0x804u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203de87 => {
  { let v: u32 = 0x411u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203de8d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203de8d); }
 let mut pc: u32 = 0x1203de8d;
 loop { match pc {
 0x1203de8d => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x40u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x123508c0u32; cpu.edi = v; }
  { cpu.stos(4, true); }
  { cpu.stos(1, false); }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = 0x123507b0u32; cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x123507a0u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x123507bcu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x123509c4u32, v); }
  { cpu.stos(4, false); }
  { cpu.stos(4, false); }
  { cpu.stos(4, false); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203deb6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203deb6); }
 let mut pc: u32 = 0x1203deb6;
 loop { match pc {
 0x1203deb6 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x514u32); cpu.esp = v; }
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x123507a0u32); cpu.push(v); }
  let t = cpu.r32(0x120410dcu32); cpu.push(0x1203ded0); cpu.call(t);
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x1203dfef; continue; }
  pc = 0x1203ded9; continue;
 }
 0x1203ded9 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x100u32; cpu.esi = v; }
  pc = 0x1203dee0; continue;
 }
 0x1203dee0 => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xfffffeecu32.wrapping_add(cpu.ebp).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.cf { pc = 0x1203dee0; continue; }
  pc = 0x1203deec; continue;
 }
 0x1203deec => {
  { let v: u8 = cpu.r8(0xfffffff2u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = 0x20u8; cpu.w8(0xfffffeecu32.wrapping_add(cpu.ebp), v); }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x1203df31; continue; }
  pc = 0x1203defa; continue;
 }
 0x1203defa => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0xfffffff3u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  pc = 0x1203deff; continue;
 }
 0x1203deff => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.edx)) as u32; cpu.ecx = v; }
  { let v: u32 = (cpu.eax as u8) as u32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1203df26; continue; }
  pc = 0x1203df09; continue;
 }
 0x1203df09 => {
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
  pc = 0x1203df26; continue;
 }
 0x1203df26 => {
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.edx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if !cpu.zf { pc = 0x1203deff; continue; }
  pc = 0x1203df2f; continue;
 }
 0x1203df2f => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x1203df31; continue;
 }
 0x1203df31 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0xfffffaecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.r32(0x123509c4u32); cpu.push(v); }
  { let v = cpu.r32(0x123507a0u32); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffeecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x1203df55); f_1203c2ca(cpu);
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0xfffffdecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.r32(0x123507a0u32); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffeecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x123509c4u32); cpu.push(v); }
  cpu.push(0x1203df79); f_12038945(cpu);
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0xfffffcecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.r32(0x123507a0u32); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffeecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x200u32; cpu.push(v); }
  { let v = cpu.r32(0x123509c4u32); cpu.push(v); }
  cpu.push(0x1203dfa1); f_12038945(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x5cu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0xfffffaecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x1203dfac; continue;
 }
 0x1203dfac => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { cpu.and8((cpu.edx as u8), 0x1u8); }
  if cpu.zf { pc = 0x1203dfca; continue; }
  pc = 0x1203dfb4; continue;
 }
 0x1203dfb4 => {
  { let v: u8 = cpu.r8(0x123508c1u32.wrapping_add(cpu.eax)) | 0x10u8; cpu.w8(0x123508c1u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0xfffffdecu32.wrapping_add(cpu.ebp).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  pc = 0x1203dfc2; continue;
 }
 0x1203dfc2 => {
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x123507c0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1203dfe6; continue;
 }
 0x1203dfca => {
  { cpu.and8((cpu.edx as u8), 0x2u8); }
  if cpu.zf { pc = 0x1203dfdf; continue; }
  pc = 0x1203dfcf; continue;
 }
 0x1203dfcf => {
  { let v: u8 = cpu.r8(0x123508c1u32.wrapping_add(cpu.eax)) | 0x20u8; cpu.w8(0x123508c1u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0xfffffcecu32.wrapping_add(cpu.ebp).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  pc = 0x1203dfc2; continue;
 }
 0x1203dfdf => {
  { let v: u8 = cpu.r8(0x123507c0u32.wrapping_add(cpu.eax)) & 0x0u8; cpu.w8(0x123507c0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1203dfe6; continue;
 }
 0x1203dfe6 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.cf { pc = 0x1203dfac; continue; }
  pc = 0x1203dfed; continue;
 }
 0x1203dfed => {
  pc = 0x1203e038; continue;
 }
 0x1203dfef => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x100u32; cpu.esi = v; }
  pc = 0x1203dff6; continue;
 }
 0x1203dff6 => {
  { cpu.sub32(cpu.eax, 0x41u32); }
  if cpu.cf { pc = 0x1203e014; continue; }
  pc = 0x1203dffb; continue;
 }
 0x1203dffb => {
  { cpu.sub32(cpu.eax, 0x5au32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1203e014; continue; }
  pc = 0x1203e000; continue;
 }
 0x1203e000 => {
  { let v: u8 = cpu.r8(0x123508c1u32.wrapping_add(cpu.eax)) | 0x10u8; cpu.w8(0x123508c1u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8).wrapping_add(0x20u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  pc = 0x1203e00c; continue;
 }
 0x1203e00c => {
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x123507c0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1203e033; continue;
 }
 0x1203e014 => {
  { cpu.sub32(cpu.eax, 0x61u32); }
  if cpu.cf { pc = 0x1203e02c; continue; }
  pc = 0x1203e019; continue;
 }
 0x1203e019 => {
  { cpu.sub32(cpu.eax, 0x7au32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1203e02c; continue; }
  pc = 0x1203e01e; continue;
 }
 0x1203e01e => {
  { let v: u8 = cpu.r8(0x123508c1u32.wrapping_add(cpu.eax)) | 0x20u8; cpu.w8(0x123508c1u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8).wrapping_sub(0x20u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  pc = 0x1203e00c; continue;
 }
 0x1203e02c => {
  { let v: u8 = cpu.r8(0x123507c0u32.wrapping_add(cpu.eax)) & 0x0u8; cpu.w8(0x123507c0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1203e033; continue;
 }
 0x1203e033 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.cf { pc = 0x1203dff6; continue; }
  pc = 0x1203e038; continue;
 }
 0x1203e038 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203e03b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203e03b); }
 let mut pc: u32 = 0x1203e03b;
 loop { match pc {
 0x1203e03b => {
  { cpu.sub32(cpu.r32(0x12351b28u32), 0x0u32); }
  if !cpu.zf { pc = 0x1203e056; continue; }
  pc = 0x1203e044; continue;
 }
 0x1203e044 => {
  { let v = 0xfffffffdu32; cpu.push(v); }
  cpu.push(0x1203e04b); f_1203dc63(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x12351b28u32, v); }
  pc = 0x1203e056; continue;
 }
 0x1203e056 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203e057(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203e057); }
 let mut pc: u32 = 0x1203e057;
 loop { match pc {
 0x1203e057 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x1219e97cu32), cpu.ebx); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.zf { pc = 0x1203e0a6; continue; }
  pc = 0x1203e064; continue;
 }
 0x1203e064 => {
  { let v = 0x120419ccu32; cpu.push(v); }
  let t = cpu.r32(0x120410e8u32); cpu.push(0x1203e06f); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x1203e0dc; continue; }
  pc = 0x1203e075; continue;
 }
 0x1203e075 => {
  { let v: u32 = cpu.r32(0x12041020u32); cpu.esi = v; }
  { let v = 0x120419c0u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x1203e083); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0x1219e97cu32, v); }
  if cpu.zf { pc = 0x1203e0dc; continue; }
  pc = 0x1203e08c; continue;
 }
 0x1203e08c => {
  { let v = 0x120419b0u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x1203e094); cpu.call(t);
  { let v = 0x1204199cu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x1219e980u32, v); }
  let t = cpu.esi; cpu.push(0x1203e0a1); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x1219e984u32, v); }
  pc = 0x1203e0a6; continue;
 }
 0x1203e0a6 => {
  { let v: u32 = cpu.r32(0x1219e980u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1203e0c5; continue; }
  pc = 0x1203e0af; continue;
 }
 0x1203e0af => {
  let t = cpu.eax; cpu.push(0x1203e0b1); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x1203e0c5; continue; }
  pc = 0x1203e0b7; continue;
 }
 0x1203e0b7 => {
  { let v: u32 = cpu.r32(0x1219e984u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1203e0c5; continue; }
  pc = 0x1203e0c0; continue;
 }
 0x1203e0c0 => {
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.eax; cpu.push(0x1203e0c3); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x1203e0c5; continue;
 }
 0x1203e0c5 => {
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x1219e97cu32); cpu.push(0x1203e0d8); cpu.call(t);
  pc = 0x1203e0d8; continue;
 }
 0x1203e0d8 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203e0dc => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1203e0d8; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203e0e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203e0e0); }
 let mut pc: u32 = 0x1203e0e0;
 loop { match pc {
 0x1203e0e0 => {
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
  if cpu.zf { pc = 0x1203e15b; continue; }
  pc = 0x1203e0f4; continue;
 }
 0x1203e0f4 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x1203e13e; continue; }
  pc = 0x1203e0f8; continue;
 }
 0x1203e0f8 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x4u32); cpu.eax = v; }
  if cpu.zf { pc = 0x1203e13e; continue; }
  pc = 0x1203e0fd; continue;
 }
 0x1203e0fd => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x3u32); cpu.eax = v; }
  if cpu.zf { pc = 0x1203e13e; continue; }
  pc = 0x1203e102; continue;
 }
 0x1203e102 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x4u32); cpu.eax = v; }
  if cpu.zf { pc = 0x1203e131; continue; }
  pc = 0x1203e107; continue;
 }
 0x1203e107 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x6u32); cpu.eax = v; }
  if cpu.zf { pc = 0x1203e124; continue; }
  pc = 0x1203e10c; continue;
 }
 0x1203e10c => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x1203e117; continue; }
  pc = 0x1203e10f; continue;
 }
 0x1203e10f => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x1203e25d; continue;
 }
 0x1203e117 => {
  { let v: u32 = cpu.r32(0x1219e990u32); cpu.ebx = v; }
  { let v: u32 = 0x1219e990u32; cpu.edi = v; }
  pc = 0x1203e166; continue;
 }
 0x1203e124 => {
  { let v: u32 = cpu.r32(0x1219e98cu32); cpu.ebx = v; }
  { let v: u32 = 0x1219e98cu32; cpu.edi = v; }
  pc = 0x1203e166; continue;
 }
 0x1203e131 => {
  { let v: u32 = cpu.r32(0x1219e994u32); cpu.ebx = v; }
  { let v: u32 = 0x1219e994u32; cpu.edi = v; }
  pc = 0x1203e166; continue;
 }
 0x1203e13e => {
  cpu.push(0x1203e143); f_12036601(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v = cpu.r32(0x50u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1203e150); f_1203e262(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x8u32); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = v; }
  pc = 0x1203e178; continue;
 }
 0x1203e15b => {
  { let v: u32 = cpu.r32(0x1219e988u32); cpu.ebx = v; }
  { let v: u32 = 0x1219e988u32; cpu.edi = v; }
  pc = 0x1203e166; continue;
 }
 0x1203e166 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x1203e174); f_12038114(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1203e178; continue;
 }
 0x1203e178 => {
  { cpu.sub32(cpu.ebx, 0x1u32); }
  if !cpu.zf { pc = 0x1203e193; continue; }
  pc = 0x1203e17d; continue;
 }
 0x1203e17d => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x1203e25b; continue; }
  pc = 0x1203e187; continue;
 }
 0x1203e187 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1203e18d); f_12038175(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1203e25b; continue;
 }
 0x1203e193 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.sub32(cpu.ebx, cpu.ecx); }
  if !cpu.zf { pc = 0x1203e1ad; continue; }
  pc = 0x1203e199; continue;
 }
 0x1203e199 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if cpu.zf { pc = 0x1203e1a6; continue; }
  pc = 0x1203e19e; continue;
 }
 0x1203e19e => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x1203e1a5); f_12038175(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1203e1a6; continue;
 }
 0x1203e1a6 => {
  { let v = 0x3u32; cpu.push(v); }
  cpu.push(0x1203e1ad); f_120368cd(cpu);
  pc = 0x1203e1ad; continue;
 }
 0x1203e1ad => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x8u32); }
  if cpu.zf { pc = 0x1203e1bf; continue; }
  pc = 0x1203e1b5; continue;
 }
 0x1203e1b5 => {
  { cpu.sub32(cpu.eax, 0xbu32); }
  if cpu.zf { pc = 0x1203e1bf; continue; }
  pc = 0x1203e1ba; continue;
 }
 0x1203e1ba => {
  { cpu.sub32(cpu.eax, 0x4u32); }
  if !cpu.zf { pc = 0x1203e1da; continue; }
  pc = 0x1203e1bf; continue;
 }
 0x1203e1bf => {
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { cpu.sub32(cpu.eax, 0x8u32); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x54u32.wrapping_add(cpu.esi), v); }
  if !cpu.zf { pc = 0x1203e216; continue; }
  pc = 0x1203e1cd; continue;
 }
 0x1203e1cd => {
  { let v: u32 = cpu.r32(0x58u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = 0x8cu32; cpu.w32(0x58u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203e1da; continue;
 }
 0x1203e1da => {
  { cpu.sub32(cpu.eax, 0x8u32); }
  if !cpu.zf { pc = 0x1203e216; continue; }
  pc = 0x1203e1df; continue;
 }
 0x1203e1df => {
  { let v: u32 = cpu.r32(0x1204b558u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1204b55cu32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1203e218; continue; }
  pc = 0x1203e1f0; continue;
 }
 0x1203e1f0 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  pc = 0x1203e1f6; continue;
 }
 0x1203e1f6 => {
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0xcu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1))) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x1204b558u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x1204b55cu32); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.edx); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, cpu.edi); }
  if (cpu.sf != cpu.of) { pc = 0x1203e1f6; continue; }
  pc = 0x1203e214; continue;
 }
 0x1203e214 => {
  pc = 0x1203e218; continue;
 }
 0x1203e216 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x1203e218; continue;
 }
 0x1203e218 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x1203e226; continue; }
  pc = 0x1203e21e; continue;
 }
 0x1203e21e => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x1203e225); f_12038175(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1203e226; continue;
 }
 0x1203e226 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x8u32); }
  if !cpu.zf { pc = 0x1203e237; continue; }
  pc = 0x1203e22c; continue;
 }
 0x1203e22c => {
  { let v = cpu.r32(0x58u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = 0x8u32; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x1203e233); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1203e249; continue;
 }
 0x1203e237 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x1203e23c); cpu.call(t);
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0xbu32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x1203e249; continue; }
  pc = 0x1203e243; continue;
 }
 0x1203e243 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x4u32); }
  if !cpu.zf { pc = 0x1203e25b; continue; }
  pc = 0x1203e249; continue;
 }
 0x1203e249 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x8u32); }
  { let v: u32 = cpu.eax; cpu.w32(0x54u32.wrapping_add(cpu.esi), v); }
  if !cpu.zf { pc = 0x1203e25b; continue; }
  pc = 0x1203e255; continue;
 }
 0x1203e255 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x58u32.wrapping_add(cpu.esi), v); }
  pc = 0x1203e25b; continue;
 }
 0x1203e25b => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1203e25d; continue;
 }
 0x1203e25d => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203e262(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203e262); }
 let mut pc: u32 = 0x1203e262;
 loop { match pc {
 0x1203e262 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x1204b564u32); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.edx)), cpu.esi); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  if cpu.zf { pc = 0x1203e28b; continue; }
  pc = 0x1203e279; continue;
 }
 0x1203e279 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.edi.wrapping_mul(4)); cpu.edi = v; }
  pc = 0x1203e27f; continue;
 }
 0x1203e27f => {
  { let v: u32 = cpu.eax.wrapping_add(0xcu32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if !cpu.cf { pc = 0x1203e28b; continue; }
  pc = 0x1203e286; continue;
 }
 0x1203e286 => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.eax)), cpu.esi); }
  if !cpu.zf { pc = 0x1203e27f; continue; }
  pc = 0x1203e28b; continue;
 }
 0x1203e28b => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.cf { pc = 0x1203e29a; continue; }
  pc = 0x1203e295; continue;
 }
 0x1203e295 => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.eax)), cpu.esi); }
  if cpu.zf { pc = 0x1203e29c; continue; }
  pc = 0x1203e29a; continue;
 }
 0x1203e29a => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1203e29c; continue;
 }
 0x1203e29c => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203e29f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203e29f); }
 let mut pc: u32 = 0x1203e29f;
 loop { match pc {
 0x1203e29f => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.edx); }
  if cpu.cf { pc = 0x1203e2b5; continue; }
  pc = 0x1203e2b1; continue;
 }
 0x1203e2b1 => {
  { cpu.sub32(cpu.ecx, cpu.esi); }
  if !cpu.cf { pc = 0x1203e2b8; continue; }
  pc = 0x1203e2b5; continue;
 }
 0x1203e2b5 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x1203e2b8; continue;
 }
 0x1203e2b8 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203e2c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203e2c0); }
 let mut pc: u32 = 0x1203e2c0;
 loop { match pc {
 0x1203e2c0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x1203e2d4); f_1203e29f(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1203e2f2; continue; }
  pc = 0x1203e2db; continue;
 }
 0x1203e2db => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(v); }
  cpu.push(0x1203e2e8); f_1203e29f(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1203e2f2; continue; }
  pc = 0x1203e2ef; continue;
 }
 0x1203e2ef => {
  { let v: u32 = cpu.inc32(cpu.r32(0x8u32.wrapping_add(cpu.esi))); cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x1203e2f2; continue;
 }
 0x1203e2f2 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(v); }
  cpu.push(0x1203e300); f_1203e29f(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1203e30a; continue; }
  pc = 0x1203e307; continue;
 }
 0x1203e307 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x8u32.wrapping_add(cpu.esi))); cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x1203e30a; continue;
 }
 0x1203e30a => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(v); }
  cpu.push(0x1203e318); f_1203e29f(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203e31e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203e31e); }
 let mut pc: u32 = 0x1203e31e;
 loop { match pc {
 0x1203e31e => {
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
pub fn f_1203e34c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203e34c); }
 let mut pc: u32 = 0x1203e34c;
 loop { match pc {
 0x1203e34c => {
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
pub fn f_1203e379(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203e379); }
 let mut pc: u32 = 0x1203e379;
 loop { match pc {
 0x1203e379 => {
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
  if (cpu.cf || cpu.zf) { pc = 0x1203e3ed; continue; }
  pc = 0x1203e39c; continue;
 }
 0x1203e39c => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203e3a0; continue;
 }
 0x1203e3a0 => {
  { let v: u32 = cpu.ebx; cpu.esi = v; }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { cpu.movs(4, false); }
  { cpu.movs(4, false); }
  { let v = cpu.ebx; cpu.push(v); }
  { cpu.movs(4, false); }
  cpu.push(0x1203e3ae); f_1203e31e(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1203e3b4); f_1203e31e(cpu);
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1203e3be); f_1203e2c0(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1203e3c4); f_1203e31e(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1203e3df); f_1203e2c0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x8u32.wrapping_add(cpu.ebp))); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.dec32(cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x1203e3a0; continue; }
  pc = 0x1203e3ea; continue;
 }
 0x1203e3ea => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x1203e3ed; continue;
 }
 0x1203e3ed => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebx)), cpu.edx); }
  if !cpu.zf { pc = 0x1203e41a; continue; }
  pc = 0x1203e3f2; continue;
 }
 0x1203e3f2 => {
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
  pc = 0x1203e3ed; continue;
 }
 0x1203e41a => {
  { let v: u32 = 0x8000u32; cpu.esi = v; }
  pc = 0x1203e41f; continue;
 }
 0x1203e41f => {
  { cpu.and32(cpu.r32(0x8u32.wrapping_add(cpu.ebx)), cpu.esi); }
  if !cpu.zf { pc = 0x1203e434; continue; }
  pc = 0x1203e424; continue;
 }
 0x1203e424 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1203e42a); f_1203e31e(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)).wrapping_add(0xffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1203e41f; continue;
 }
 0x1203e434 => {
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
pub fn f_1203e440(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203e440); }
 let mut pc: u32 = 0x1203e440;
 loop { match pc {
 0x1203e440 => {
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
  if cpu.zf { pc = 0x1203e4a2; continue; }
  pc = 0x1203e49c; continue;
 }
 0x1203e49c => {
  { let v: u8 = 0x2du8; cpu.w8(0x2u32.wrapping_add(cpu.ebx), v); }
  pc = 0x1203e4a6; continue;
 }
 0x1203e4a2 => {
  { let v: u8 = 0x20u8; cpu.w8(0x2u32.wrapping_add(cpu.ebx), v); }
  pc = 0x1203e4a6; continue;
 }
 0x1203e4a6 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { cpu.and16((cpu.edx as u16), (cpu.edx as u16)); }
  if !cpu.zf { pc = 0x1203e4cc; continue; }
  pc = 0x1203e4ae; continue;
 }
 0x1203e4ae => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x1203e4cc; continue; }
  pc = 0x1203e4b2; continue;
 }
 0x1203e4b2 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), cpu.edi); }
  if !cpu.zf { pc = 0x1203e4cc; continue; }
  pc = 0x1203e4b7; continue;
 }
 0x1203e4b7 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.ebx)) & 0x0u16; cpu.w16(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = 0x20u8; cpu.w8(0x2u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = 0x1u8; cpu.w8(0x3u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = 0x30u8; cpu.w8(0x4u32.wrapping_add(cpu.ebx), v); }
  pc = 0x1203e6ca; continue;
 }
 0x1203e4cc => {
  { cpu.sub16((cpu.edx as u16), (cpu.esi as u16)); }
  if !cpu.zf { pc = 0x1203e54b; continue; }
  pc = 0x1203e4d1; continue;
 }
 0x1203e4d1 => {
  { let v: u32 = 0x80000000u32; cpu.eax = v; }
  { let v: u16 = 0x1u16; cpu.w16(0x0u32.wrapping_add(cpu.ebx), v); }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if !cpu.zf { pc = 0x1203e4e5; continue; }
  pc = 0x1203e4df; continue;
 }
 0x1203e4df => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x1203e4f4; continue; }
  pc = 0x1203e4e5; continue;
 }
 0x1203e4e5 => {
  { cpu.and32(cpu.edi, 0x40000000u32); }
  if !cpu.zf { pc = 0x1203e4f4; continue; }
  pc = 0x1203e4ed; continue;
 }
 0x1203e4ed => {
  { let v = 0x120419f0u32; cpu.push(v); }
  pc = 0x1203e53a; continue;
 }
 0x1203e4f4 => {
  { cpu.and16((cpu.ecx as u16), (cpu.ecx as u16)); }
  if cpu.zf { pc = 0x1203e50e; continue; }
  pc = 0x1203e4f9; continue;
 }
 0x1203e4f9 => {
  { cpu.sub32(cpu.edi, 0xc0000000u32); }
  if !cpu.zf { pc = 0x1203e50e; continue; }
  pc = 0x1203e501; continue;
 }
 0x1203e501 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x1203e535; continue; }
  pc = 0x1203e507; continue;
 }
 0x1203e507 => {
  { let v = 0x120419e8u32; cpu.push(v); }
  pc = 0x1203e51d; continue;
 }
 0x1203e50e => {
  { cpu.sub32(cpu.edi, cpu.eax); }
  if !cpu.zf { pc = 0x1203e535; continue; }
  pc = 0x1203e512; continue;
 }
 0x1203e512 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x1203e535; continue; }
  pc = 0x1203e518; continue;
 }
 0x1203e518 => {
  { let v = 0x120419e0u32; cpu.push(v); }
  pc = 0x1203e51d; continue;
 }
 0x1203e51d => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203e526); f_1203adc0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u8 = 0x5u8; cpu.w8(0x3u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1203e52c; continue;
 }
 0x1203e52c => {
  { let v: u32 = cpu.and32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203e6a3; continue;
 }
 0x1203e535 => {
  { let v = 0x120419d8u32; cpu.push(v); }
  pc = 0x1203e53a; continue;
 }
 0x1203e53a => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203e543); f_1203adc0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u8 = 0x6u8; cpu.w8(0x3u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1203e52c; continue;
 }
 0x1203e54b => {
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
  cpu.push(0x1203e591); f_1203eb31(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub16(cpu.r16(0xfffffffau32.wrapping_add(cpu.ebp)), 0x3fffu16); }
  if cpu.cf { pc = 0x1203e5ac; continue; }
  pc = 0x1203e59c; continue;
 }
 0x1203e59c => {
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203e5aa); f_1203e911(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1203e5ac; continue;
 }
 0x1203e5ac => {
  { cpu.and8(cpu.r8(0x18u32.wrapping_add(cpu.ebp)), 0x1u8); }
  { let v: u16 = (cpu.esi as u16); cpu.w16(0x0u32.wrapping_add(cpu.ebx), v); }
  if cpu.zf { pc = 0x1203e5c6; continue; }
  pc = 0x1203e5b5; continue;
 }
 0x1203e5b5 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = (cpu.esi as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.eax); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1203e5c9; continue; }
  pc = 0x1203e5c1; continue;
 }
 0x1203e5c1 => {
  pc = 0x1203e4b7; continue;
 }
 0x1203e5c6 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  pc = 0x1203e5c9; continue;
 }
 0x1203e5c9 => {
  { cpu.sub32(cpu.edi, 0x15u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1203e5d1; continue; }
  pc = 0x1203e5ce; continue;
 }
 0x1203e5ce => {
  { let v = 0x15u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x1203e5d1; continue;
 }
 0x1203e5d1 => {
  { let v: u32 = cpu.r16(0xfffffffau32.wrapping_add(cpu.ebp)) as u32; cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_sub(0x3ffeu32); cpu.esi = v; }
  { let v: u16 = cpu.r16(0xfffffffau32.wrapping_add(cpu.ebp)) & 0x0u16; cpu.w16(0xfffffffau32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x8u32; cpu.w32(0x1cu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203e5e7; continue;
 }
 0x1203e5e7 => {
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203e5f0); f_1203e31e(cpu);
  { let v: u32 = cpu.dec32(cpu.r32(0x1cu32.wrapping_add(cpu.ebp))); cpu.w32(0x1cu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x1203e5e7; continue; }
  pc = 0x1203e5f6; continue;
 }
 0x1203e5f6 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.sf == cpu.of) { pc = 0x1203e611; continue; }
  pc = 0x1203e5fa; continue;
 }
 0x1203e5fa => {
  { let v: u32 = cpu.neg32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.and32(cpu.esi, 0xffu32); cpu.esi = v; }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1203e611; continue; }
  pc = 0x1203e604; continue;
 }
 0x1203e604 => {
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203e60d); f_1203e34c(cpu);
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x1203e604; continue; }
  pc = 0x1203e611; continue;
 }
 0x1203e611 => {
  { let v: u32 = 0x1u32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.ebp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1203e66e; continue; }
  pc = 0x1203e61e; continue;
 }
 0x1203e61e => {
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203e621; continue;
 }
 0x1203e621 => {
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.esi = v; }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { cpu.movs(4, false); }
  { cpu.movs(4, false); }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { cpu.movs(4, false); }
  cpu.push(0x1203e633); f_1203e31e(cpu);
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203e63c); f_1203e31e(cpu);
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203e649); f_1203e2c0(cpu);
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203e652); f_1203e31e(cpu);
  { let v: u8 = cpu.r8(0xfffffffbu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0xfffffffbu32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0xfffffffbu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x30u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.r32(0x1cu32.wrapping_add(cpu.ebp))); cpu.w32(0x1cu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.dec32(cpu.r32(0x14u32.wrapping_add(cpu.ebp))); cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  if !cpu.zf { pc = 0x1203e621; continue; }
  pc = 0x1203e66b; continue;
 }
 0x1203e66b => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x1203e66e; continue;
 }
 0x1203e66e => {
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { cpu.sub8((cpu.ecx as u8), 0x35u8); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebx); cpu.ecx = v; }
  if (cpu.sf != cpu.of) { pc = 0x1203e6ab; continue; }
  pc = 0x1203e67b; continue;
 }
 0x1203e67b => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.cf { pc = 0x1203e68e; continue; }
  pc = 0x1203e67f; continue;
 }
 0x1203e67f => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x39u8); }
  if !cpu.zf { pc = 0x1203e68a; continue; }
  pc = 0x1203e684; continue;
 }
 0x1203e684 => {
  { let v: u8 = 0x30u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  pc = 0x1203e67b; continue;
 }
 0x1203e68a => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.cf { pc = 0x1203e692; continue; }
  pc = 0x1203e68e; continue;
 }
 0x1203e68e => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u16 = cpu.inc16(cpu.r16(0x0u32.wrapping_add(cpu.ebx))); cpu.w16(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x1203e692; continue;
 }
 0x1203e692 => {
  { let v: u8 = cpu.inc8(cpu.r8(0x0u32.wrapping_add(cpu.eax))); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1203e694; continue;
 }
 0x1203e694 => {
  { let v: u8 = (cpu.eax as u8).wrapping_sub((cpu.ebx as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_sub(0x3u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = (cpu.eax as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u8 = cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(1))), 0x0u8); cpu.w8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(1)), v); }
  pc = 0x1203e6a3; continue;
 }
 0x1203e6a3 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x1203e6a6; continue;
 }
 0x1203e6a6 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203e6ab => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.cf { pc = 0x1203e6bb; continue; }
  pc = 0x1203e6af; continue;
 }
 0x1203e6af => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x30u8); }
  if !cpu.zf { pc = 0x1203e6b7; continue; }
  pc = 0x1203e6b4; continue;
 }
 0x1203e6b4 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  pc = 0x1203e6ab; continue;
 }
 0x1203e6b7 => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.cf { pc = 0x1203e694; continue; }
  pc = 0x1203e6bb; continue;
 }
 0x1203e6bb => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.ebx)) & 0x0u16; cpu.w16(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = 0x20u8; cpu.w8(0x2u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = 0x1u8; cpu.w8(0x3u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = 0x30u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1203e6ca; continue;
 }
 0x1203e6ca => {
  { let v: u8 = cpu.and8(cpu.r8(0x5u32.wrapping_add(cpu.ebx)), 0x0u8); cpu.w8(0x5u32.wrapping_add(cpu.ebx), v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x1203e6a6; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203e6d3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203e6d3); }
 let mut pc: u32 = 0x1203e6d3;
 loop { match pc {
 0x1203e6d3 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.r32(0x12350ae0u32)); }
  if !cpu.cf { pc = 0x1203e720; continue; }
  pc = 0x1203e6e0; continue;
 }
 0x1203e6e0 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x123509e0u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4))), 0x1u8); }
  if cpu.zf { pc = 0x1203e720; continue; }
  pc = 0x1203e6fb; continue;
 }
 0x1203e6fb => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1203e702); f_1203c779(cpu);
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1203e710); f_1203e738(cpu);
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  cpu.push(0x1203e718); f_1203c7d8(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203e720 => {
  cpu.push(0x1203e725); f_1203c507(cpu);
  { let v: u32 = 0x9u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x1203e730); f_1203c510(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) & 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203e738(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203e738); }
 let mut pc: u32 = 0x1203e738;
 loop { match pc {
 0x1203e738 => {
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
  if cpu.zf { pc = 0x1203e90a; continue; }
  pc = 0x1203e754; continue;
 }
 0x1203e754 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x123509e0u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = 0x123509e0u32.wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 2u32); cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), 0x2u8); }
  if !cpu.zf { pc = 0x1203e90a; continue; }
  pc = 0x1203e781; continue;
 }
 0x1203e781 => {
  { cpu.and8((cpu.ecx as u8), 0x48u8); }
  if cpu.zf { pc = 0x1203e7a3; continue; }
  pc = 0x1203e786; continue;
 }
 0x1203e786 => {
  { let v: u8 = cpu.r8(0x5u32.wrapping_add(cpu.eax)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0xau8); }
  if cpu.zf { pc = 0x1203e7a3; continue; }
  pc = 0x1203e78d; continue;
 }
 0x1203e78d => {
  { let v: u32 = cpu.dec32(cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0xau8; cpu.w8(0x5u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  pc = 0x1203e7a3; continue;
 }
 0x1203e7a3 => {
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.push(v); }
  let t = cpu.r32(0x120410ecu32); cpu.push(0x1203e7b8); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1203e7f5; continue; }
  pc = 0x1203e7bc; continue;
 }
 0x1203e7bc => {
  let t = cpu.r32(0x12041040u32); cpu.push(0x1203e7c2); cpu.call(t);
  { let v = 0x5u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if !cpu.zf { pc = 0x1203e7dd; continue; }
  pc = 0x1203e7c9; continue;
 }
 0x1203e7c9 => {
  cpu.push(0x1203e7ce); f_1203c507(cpu);
  { let v: u32 = 0x9u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x1203e7d9); f_1203c510(cpu);
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1203e7ed; continue;
 }
 0x1203e7dd => {
  { cpu.sub32(cpu.eax, 0x6du32); }
  if cpu.zf { pc = 0x1203e90a; continue; }
  pc = 0x1203e7e6; continue;
 }
 0x1203e7e6 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203e7ec); f_1203c494(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1203e7ed; continue;
 }
 0x1203e7ed => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x1203e90c; continue;
 }
 0x1203e7f5 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)).wrapping_add(cpu.edx); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), 0x80u8); }
  if cpu.zf { pc = 0x1203e905; continue; }
  pc = 0x1203e80d; continue;
 }
 0x1203e80d => {
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x1203e81a; continue; }
  pc = 0x1203e811; continue;
 }
 0x1203e811 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ebx)), 0xau8); }
  if !cpu.zf { pc = 0x1203e81a; continue; }
  pc = 0x1203e816; continue;
 }
 0x1203e816 => {
  { let v: u8 = (cpu.eax as u8) | 0x4u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x1203e81c; continue;
 }
 0x1203e81a => {
  { let v: u8 = (cpu.eax as u8) & 0xfbu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x1203e81c; continue;
 }
 0x1203e81c => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  if !cpu.cf { pc = 0x1203e8ff; continue; }
  pc = 0x1203e834; continue;
 }
 0x1203e834 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0x1au8); }
  if cpu.zf { pc = 0x1203e8ef; continue; }
  pc = 0x1203e841; continue;
 }
 0x1203e841 => {
  { cpu.sub8((cpu.eax as u8), 0xdu8); }
  if cpu.zf { pc = 0x1203e850; continue; }
  pc = 0x1203e845; continue;
 }
 0x1203e845 => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203e8e1; continue;
 }
 0x1203e850 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if !cpu.cf { pc = 0x1203e86e; continue; }
  pc = 0x1203e856; continue;
 }
 0x1203e856 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0xau8); }
  if !cpu.zf { pc = 0x1203e865; continue; }
  pc = 0x1203e85f; continue;
 }
 0x1203e85f => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)).wrapping_add(0x2u32); cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203e8c3; continue;
 }
 0x1203e865 => {
  { let v: u8 = 0xdu8; cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203e8e1; continue;
 }
 0x1203e86e => {
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.push(v); }
  let t = cpu.r32(0x120410ecu32); cpu.push(0x1203e888); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1203e896; continue; }
  pc = 0x1203e88c; continue;
 }
 0x1203e88c => {
  let t = cpu.r32(0x12041040u32); cpu.push(0x1203e892); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1203e8dd; continue; }
  pc = 0x1203e896; continue;
 }
 0x1203e896 => {
  { cpu.sub32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x1203e8dd; continue; }
  pc = 0x1203e89c; continue;
 }
 0x1203e89c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))), 0x48u8); }
  if cpu.zf { pc = 0x1203e8b8; continue; }
  pc = 0x1203e8a5; continue;
 }
 0x1203e8a5 => {
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0xau8); }
  if cpu.zf { pc = 0x1203e8c3; continue; }
  pc = 0x1203e8ac; continue;
 }
 0x1203e8ac => {
  { let v: u8 = 0xdu8; cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x5u32.wrapping_add(cpu.ecx).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  pc = 0x1203e8e1; continue;
 }
 0x1203e8b8 => {
  { cpu.sub32(cpu.ebx, cpu.r32(0xcu32.wrapping_add(cpu.ebp))); }
  if !cpu.zf { pc = 0x1203e8c8; continue; }
  pc = 0x1203e8bd; continue;
 }
 0x1203e8bd => {
  { cpu.sub8(cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)), 0xau8); }
  if !cpu.zf { pc = 0x1203e8c8; continue; }
  pc = 0x1203e8c3; continue;
 }
 0x1203e8c3 => {
  { let v: u8 = 0xau8; cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x1203e8e0; continue;
 }
 0x1203e8c8 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1203e8d4); f_1203b6ea(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub8(cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)), 0xau8); }
  if cpu.zf { pc = 0x1203e8e1; continue; }
  pc = 0x1203e8dd; continue;
 }
 0x1203e8dd => {
  { let v: u8 = 0xdu8; cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x1203e8e0; continue;
 }
 0x1203e8e0 => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x1203e8e1; continue;
 }
 0x1203e8e1 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if cpu.cf { pc = 0x1203e834; continue; }
  pc = 0x1203e8ed; continue;
 }
 0x1203e8ed => {
  pc = 0x1203e8ff; continue;
 }
 0x1203e8ef => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.esi = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), 0x40u8); }
  if !cpu.zf { pc = 0x1203e8ff; continue; }
  pc = 0x1203e8fb; continue;
 }
 0x1203e8fb => {
  { let v: u8 = (cpu.eax as u8) | 0x2u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x1203e8ff; continue;
 }
 0x1203e8ff => {
  { let v: u32 = cpu.sub32(cpu.ebx, cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203e905; continue;
 }
 0x1203e905 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x1203e90c; continue;
 }
 0x1203e90a => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1203e90c; continue;
 }
 0x1203e90c => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203e911(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203e911); }
 let mut pc: u32 = 0x1203e911;
 loop { match pc {
 0x1203e911 => {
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
  if !cpu.cf { pc = 0x1203eb11; continue; }
  pc = 0x1203e959; continue;
 }
 0x1203e959 => {
  { cpu.sub16((cpu.ecx as u16), 0x7fffu16); }
  if !cpu.cf { pc = 0x1203eb11; continue; }
  pc = 0x1203e964; continue;
 }
 0x1203e964 => {
  { cpu.sub16((cpu.edx as u16), 0xbffdu16); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1203eb11; continue; }
  pc = 0x1203e96f; continue;
 }
 0x1203e96f => {
  { cpu.sub16((cpu.edx as u16), 0x3fbfu16); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1203e97a; continue; }
  pc = 0x1203e976; continue;
 }
 0x1203e976 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1203e9b4; continue;
 }
 0x1203e97a => {
  { cpu.and16((cpu.eax as u16), (cpu.eax as u16)); }
  { let v: u32 = 0x7fffffffu32; cpu.edx = v; }
  if !cpu.zf { pc = 0x1203e99c; continue; }
  pc = 0x1203e984; continue;
 }
 0x1203e984 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x8u32.wrapping_add(cpu.ebp))); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.r32(0x8u32.wrapping_add(cpu.esi)), cpu.edx); }
  if !cpu.zf { pc = 0x1203e99c; continue; }
  pc = 0x1203e98c; continue;
 }
 0x1203e98c => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.esi)), cpu.eax); }
  if !cpu.zf { pc = 0x1203e99e; continue; }
  pc = 0x1203e993; continue;
 }
 0x1203e993 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), cpu.eax); }
  if !cpu.zf { pc = 0x1203e99e; continue; }
  pc = 0x1203e997; continue;
 }
 0x1203e997 => {
  pc = 0x1203eb0b; continue;
 }
 0x1203e99c => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x1203e99e; continue;
 }
 0x1203e99e => {
  { cpu.sub16((cpu.ecx as u16), (cpu.eax as u16)); }
  if !cpu.zf { pc = 0x1203e9c1; continue; }
  pc = 0x1203e9a3; continue;
 }
 0x1203e9a3 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x8u32.wrapping_add(cpu.ebp))); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.r32(0x8u32.wrapping_add(cpu.ebx)), cpu.edx); }
  if !cpu.zf { pc = 0x1203e9c1; continue; }
  pc = 0x1203e9ab; continue;
 }
 0x1203e9ab => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.ebx)), cpu.eax); }
  if !cpu.zf { pc = 0x1203e9c1; continue; }
  pc = 0x1203e9b0; continue;
 }
 0x1203e9b0 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ebx)), cpu.eax); }
  if !cpu.zf { pc = 0x1203e9c1; continue; }
  pc = 0x1203e9b4; continue;
 }
 0x1203e9b4 => {
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x1203eb2c; continue;
 }
 0x1203e9c1 => {
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x5u32; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203e9d1; continue;
 }
 0x1203e9d1 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1203ea25; continue; }
  pc = 0x1203e9dc; continue;
 }
 0x1203e9dc => {
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebx); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203e9ed; continue;
 }
 0x1203e9ed => {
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
  cpu.push(0x1203ea0b); f_1203e29f(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1203ea18; continue; }
  pc = 0x1203ea12; continue;
 }
 0x1203ea12 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u16 = cpu.inc16(cpu.r16(0x0u32.wrapping_add(cpu.eax))); cpu.w16(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1203ea18; continue;
 }
 0x1203ea18 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)).wrapping_add(0x2u32); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)).wrapping_sub(0x2u32); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.dec32(cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x1203e9ed; continue; }
  pc = 0x1203ea25; continue;
 }
 0x1203ea25 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)).wrapping_add(0x2u32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.dec32(cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1203e9d1; continue; }
  pc = 0x1203ea35; continue;
 }
 0x1203ea35 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)).wrapping_add(0xc002u32); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub16(cpu.r16(0x8u32.wrapping_add(cpu.ebp)), 0x0u16); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1203ea68; continue; }
  pc = 0x1203ea43; continue;
 }
 0x1203ea43 => {
  { cpu.and8(cpu.r8(0xffffffe7u32.wrapping_add(cpu.ebp)), 0x80u8); }
  if !cpu.zf { pc = 0x1203ea61; continue; }
  pc = 0x1203ea49; continue;
 }
 0x1203ea49 => {
  { let v: u32 = 0xffffffdcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203ea52); f_1203e31e(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)).wrapping_add(0xffffu32); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub16(cpu.r16(0x8u32.wrapping_add(cpu.ebp)), 0x0u16); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1203ea43; continue; }
  pc = 0x1203ea61; continue;
 }
 0x1203ea61 => {
  { cpu.sub16(cpu.r16(0x8u32.wrapping_add(cpu.ebp)), 0x0u16); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1203eaa1; continue; }
  pc = 0x1203ea68; continue;
 }
 0x1203ea68 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)).wrapping_add(0xffffu32); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub16(cpu.r16(0x8u32.wrapping_add(cpu.ebp)), 0x0u16); }
  if (cpu.sf == cpu.of) { pc = 0x1203eaa1; continue; }
  pc = 0x1203ea76; continue;
 }
 0x1203ea76 => {
  { let v: u32 = cpu.r16(0x8u32.wrapping_add(cpu.ebp)) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)).wrapping_add(cpu.eax); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x1203ea81; continue;
 }
 0x1203ea81 => {
  { cpu.and8(cpu.r8(0xffffffdcu32.wrapping_add(cpu.ebp)), 0x1u8); }
  if cpu.zf { pc = 0x1203ea8a; continue; }
  pc = 0x1203ea87; continue;
 }
 0x1203ea87 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203ea8a; continue;
 }
 0x1203ea8a => {
  { let v: u32 = 0xffffffdcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203ea93); f_1203e34c(cpu);
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x1203ea81; continue; }
  pc = 0x1203ea97; continue;
 }
 0x1203ea97 => {
  { cpu.sub32(cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x1203eaa1; continue; }
  pc = 0x1203ea9d; continue;
 }
 0x1203ea9d => {
  { let v: u8 = cpu.r8(0xffffffdcu32.wrapping_add(cpu.ebp)) | 0x1u8; cpu.w8(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203eaa1; continue;
 }
 0x1203eaa1 => {
  { cpu.sub16(cpu.r16(0xffffffdcu32.wrapping_add(cpu.ebp)), 0x8000u16); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1203eab8; continue; }
  pc = 0x1203eaa9; continue;
 }
 0x1203eaa9 => {
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x1ffffu32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x18000u32); }
  if !cpu.zf { pc = 0x1203eaed; continue; }
  pc = 0x1203eab8; continue;
 }
 0x1203eab8 => {
  { cpu.sub32(cpu.r32(0xffffffdeu32.wrapping_add(cpu.ebp)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x1203eaea; continue; }
  pc = 0x1203eabe; continue;
 }
 0x1203eabe => {
  { let v: u32 = cpu.r32(0xffffffdeu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xffffffdeu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xffffffe2u32.wrapping_add(cpu.ebp)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x1203eae5; continue; }
  pc = 0x1203eac8; continue;
 }
 0x1203eac8 => {
  { let v: u32 = cpu.r32(0xffffffe2u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xffffffe2u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub16(cpu.r16(0xffffffe6u32.wrapping_add(cpu.ebp)), 0xffffu16); }
  if !cpu.zf { pc = 0x1203eadf; continue; }
  pc = 0x1203ead4; continue;
 }
 0x1203ead4 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x8u32.wrapping_add(cpu.ebp))); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = 0x8000u16; cpu.w16(0xffffffe6u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203eaed; continue;
 }
 0x1203eadf => {
  { let v: u16 = cpu.inc16(cpu.r16(0xffffffe6u32.wrapping_add(cpu.ebp))); cpu.w16(0xffffffe6u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203eaed; continue;
 }
 0x1203eae5 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffe2u32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffe2u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203eaed; continue;
 }
 0x1203eaea => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffdeu32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffdeu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203eaed; continue;
 }
 0x1203eaed => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub16((cpu.eax as u16), 0x7fffu16); }
  if !cpu.cf { pc = 0x1203eb11; continue; }
  pc = 0x1203eaf6; continue;
 }
 0x1203eaf6 => {
  { let v: u16 = cpu.r16(0xffffffdeu32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.edi); cpu.eax = v; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x2u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x6u32.wrapping_add(cpu.esi), v); }
  pc = 0x1203eb0b; continue;
 }
 0x1203eb0b => {
  { let v: u16 = (cpu.eax as u16); cpu.w16(0xau32.wrapping_add(cpu.esi), v); }
  pc = 0x1203eb2c; continue;
 }
 0x1203eb11 => {
  { let v: u16 = cpu.neg16((cpu.edi as u16)); cpu.edi = (cpu.edi & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.sbb32(cpu.edi, cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)) & 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edi & 0x80000000u32; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x7fff8000u32); cpu.edi = v; }
  { let v: u32 = cpu.and32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), 0x0u32); cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x1203eb2c; continue;
 }
 0x1203eb2c => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203eb31(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203eb31); }
 let mut pc: u32 = 0x1203eb31;
 loop { match pc {
 0x1203eb31 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x1204bb58u32; cpu.ebx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ebx.wrapping_sub(0x60u32); cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if cpu.zf { pc = 0x1203ebaa; continue; }
  pc = 0x1203eb47; continue;
 }
 0x1203eb47 => {
  if (cpu.sf == cpu.of) { pc = 0x1203eb59; continue; }
  pc = 0x1203eb49; continue;
 }
 0x1203eb49 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x1204bcb8u32; cpu.ebx = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx.wrapping_sub(0x60u32); cpu.ebx = v; }
  pc = 0x1203eb59; continue;
 }
 0x1203eb59 => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if !cpu.zf { pc = 0x1203eb64; continue; }
  pc = 0x1203eb5e; continue;
 }
 0x1203eb5e => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1203eb64; continue;
 }
 0x1203eb64 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if cpu.zf { pc = 0x1203ebaa; continue; }
  pc = 0x1203eb69; continue;
 }
 0x1203eb69 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x1203eb6b; continue;
 }
 0x1203eb6b => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x54u32); cpu.ebx = v; }
  { let v: u32 = cpu.sar32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 3u32); cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax & 0x7u32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.zf { pc = 0x1203eba3; continue; }
  pc = 0x1203eb7c; continue;
 }
 0x1203eb7c => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(4))), 0x8000u16); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.esi = v; }
  if cpu.cf { pc = 0x1203eb96; continue; }
  pc = 0x1203eb8a; continue;
 }
 0x1203eb8a => {
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { cpu.movs(4, false); }
  { cpu.movs(4, false); }
  { cpu.movs(4, false); }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff6u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff6u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.esi = v; }
  pc = 0x1203eb96; continue;
 }
 0x1203eb96 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1203eb9f); f_1203e911(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x1203eba3; continue;
 }
 0x1203eba3 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if !cpu.zf { pc = 0x1203eb6b; continue; }
  pc = 0x1203eba8; continue;
 }
 0x1203eba8 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x1203ebaa; continue;
 }
 0x1203ebaa => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203ebad(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203ebad); }
 let mut pc: u32 = 0x1203ebad;
 loop { match pc {
 0x1203ebad => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0x1004u32; cpu.eax = v; }
  cpu.push(0x1203ebba); f_12034880(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1203ebc9); f_1203b6ea(cpu);
  { let v: u32 = cpu.ebx | 0xffffffffu32; cpu.ebx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x1203eccc; continue; }
  pc = 0x1203ebda; continue;
 }
 0x1203ebda => {
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1203ebe5); f_1203b6ea(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x1203eccc; continue; }
  pc = 0x1203ebf0; continue;
 }
 0x1203ebf0 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1203ec6f; continue; }
  pc = 0x1203ebfa; continue;
 }
 0x1203ebfa => {
  { let v: u32 = 0x1000u32; cpu.ebx = v; }
  { let v: u32 = 0xffffeffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203ec0d); f_1203aeb0(cpu);
  { let v = 0x8000u32; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1203ec1a); f_1203f43c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203ec20; continue;
 }
 0x1203ec20 => {
  { cpu.sub32(cpu.edi, cpu.ebx); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  if (cpu.sf == cpu.of) { pc = 0x1203ec28; continue; }
  pc = 0x1203ec26; continue;
 }
 0x1203ec26 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x1203ec28; continue;
 }
 0x1203ec28 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffeffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1203ec38); f_1203b7c2(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x1203ec48; continue; }
  pc = 0x1203ec40; continue;
 }
 0x1203ec40 => {
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1203ec60; continue; }
  pc = 0x1203ec46; continue;
 }
 0x1203ec46 => {
  pc = 0x1203ec20; continue;
 }
 0x1203ec48 => {
  cpu.push(0x1203ec4d); f_1203c510(cpu);
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x5u32); }
  if !cpu.zf { pc = 0x1203ec5d; continue; }
  pc = 0x1203ec52; continue;
 }
 0x1203ec52 => {
  cpu.push(0x1203ec57); f_1203c507(cpu);
  { let v: u32 = 0xdu32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1203ec5d; continue;
 }
 0x1203ec5d => {
  { let v: u32 = cpu.esi | 0xffffffffu32; cpu.esi = v; }
  pc = 0x1203ec60; continue;
 }
 0x1203ec60 => {
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1203ec6b); f_1203f43c(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1203ecb7; continue;
 }
 0x1203ec6f => {
  if (cpu.sf == cpu.of) { pc = 0x1203ecb7; continue; }
  pc = 0x1203ec71; continue;
 }
 0x1203ec71 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1203ec7e); f_1203b6ea(cpu);
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1203ec86); f_1203c737(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x120410f0u32); cpu.push(0x1203ec90); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.neg32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.sbb32(cpu.esi, cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.neg32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if !cpu.zf { pc = 0x1203ecb7; continue; }
  pc = 0x1203ec9d; continue;
 }
 0x1203ec9d => {
  cpu.push(0x1203eca2); f_1203c507(cpu);
  { let v: u32 = 0xdu32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  let t = cpu.r32(0x12041040u32); cpu.push(0x1203ecae); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  cpu.push(0x1203ecb5); f_1203c510(cpu);
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1203ecb7; continue;
 }
 0x1203ecb7 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1203ecc4); f_1203b6ea(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x1203ecce; continue;
 }
 0x1203eccc => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  pc = 0x1203ecce; continue;
 }
 0x1203ecce => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203ece0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203ece0); }
 let mut pc: u32 = 0x1203ece0;
 loop { match pc {
 0x1203ece0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = 0x1219e7d4u32; cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.eax)), 0x0u32); }
  if !cpu.zf { pc = 0x1203ed33; continue; }
  pc = 0x1203ecf8; continue;
 }
 0x1203ecf8 => {
  { let v: u8 = 0xffu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edi; cpu.edi = v; }
  pc = 0x1203ecfc; continue;
 }
 0x1203ecfc => {
  { let v: u8 = cpu.or8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x1203ed2e; continue; }
  pc = 0x1203ed00; continue;
 }
 0x1203ed00 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub8(((cpu.eax >> 8) as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x1203ecfc; continue; }
  pc = 0x1203ed0a; continue;
 }
 0x1203ed0a => {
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
  if cpu.zf { pc = 0x1203ecfc; continue; }
  pc = 0x1203ed2a; continue;
 }
 0x1203ed2a => {
  { let v: u8 = cpu.sbb8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.sbb8((cpu.eax as u8), 0xffu8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x1203ed2e; continue;
 }
 0x1203ed2e => {
  { let v: u32 = (cpu.eax as u8) as i8 as i32 as u32; cpu.eax = v; }
  pc = 0x1203edab; continue;
 }
 0x1203ed33 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x12350b04u32)); cpu.w32(0x12350b04u32, v); }
  { cpu.sub32(cpu.r32(0x12350b00u32), 0x0u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1203ed47; continue; }
  pc = 0x1203ed43; continue;
 }
 0x1203ed43 => {
  { let v = 0x0u32; cpu.push(v); }
  pc = 0x1203ed5c; continue;
 }
 0x1203ed47 => {
  { let v: u32 = cpu.dec32(cpu.r32(0x12350b04u32)); cpu.w32(0x12350b04u32, v); }
  { let v = 0x13u32; cpu.push(v); }
  cpu.push(0x1203ed55); f_12038114(cpu);
  { let v: u32 = 0x1u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  pc = 0x1203ed5c; continue;
 }
 0x1203ed5c => {
  { let v: u32 = 0xffu32; cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  {  }
  pc = 0x1203ed64; continue;
 }
 0x1203ed64 => {
  { let v: u8 = cpu.or8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x1203ed8f; continue; }
  pc = 0x1203ed68; continue;
 }
 0x1203ed68 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub8((cpu.eax as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x1203ed64; continue; }
  pc = 0x1203ed72; continue;
 }
 0x1203ed72 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1203ed79); f_12034dc7(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  cpu.push(0x1203ed83); f_12034dc7(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub8((cpu.ebx as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x1203ed64; continue; }
  pc = 0x1203ed8a; continue;
 }
 0x1203ed8a => {
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x1203ed8f; continue;
 }
 0x1203ed8f => {
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x1203ed9f; continue; }
  pc = 0x1203ed96; continue;
 }
 0x1203ed96 => {
  { let v: u32 = cpu.dec32(cpu.r32(0x12350b04u32)); cpu.w32(0x12350b04u32, v); }
  pc = 0x1203eda9; continue;
 }
 0x1203ed9f => {
  { let v = 0x13u32; cpu.push(v); }
  cpu.push(0x1203eda6); f_12038175(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x1203eda9; continue;
 }
 0x1203eda9 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  pc = 0x1203edab; continue;
 }
 0x1203edab => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203eeb1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203eeb1); }
 let mut pc: u32 = 0x1203eeb1;
 loop { match pc {
 0x1203eeb1 => {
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
  if cpu.zf { pc = 0x1203eee3; continue; }
  pc = 0x1203eed6; continue;
 }
 0x1203eed6 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0xc000008fu32; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)) | cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x1203eee3; continue;
 }
 0x1203eee3 => {
  { cpu.and8((cpu.ecx as u8), 0x2u8); }
  if cpu.zf { pc = 0x1203eef6; continue; }
  pc = 0x1203eee8; continue;
 }
 0x1203eee8 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0xc0000093u32; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)) | 0x2u32; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x1203eef6; continue;
 }
 0x1203eef6 => {
  { cpu.and8((cpu.ebx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x1203ef08; continue; }
  pc = 0x1203eefa; continue;
 }
 0x1203eefa => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0xc0000091u32; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)) | 0x4u32; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x1203ef08; continue;
 }
 0x1203ef08 => {
  { cpu.and8((cpu.ecx as u8), 0x4u8); }
  if cpu.zf { pc = 0x1203ef1b; continue; }
  pc = 0x1203ef0d; continue;
 }
 0x1203ef0d => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0xc000008eu32; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)) | 0x8u32; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x1203ef1b; continue;
 }
 0x1203ef1b => {
  { cpu.and8((cpu.ecx as u8), 0x8u8); }
  if cpu.zf { pc = 0x1203ef2e; continue; }
  pc = 0x1203ef20; continue;
 }
 0x1203ef20 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0xc0000090u32; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)) | 0x10u32; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x1203ef2e; continue;
 }
 0x1203ef2e => {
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
  cpu.push(0x1203efac); f_1203f3a6(cpu);
  { cpu.and8((cpu.ebx as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x1203efb7; continue; }
  pc = 0x1203efb0; continue;
 }
 0x1203efb0 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)) | 0x10u32; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x1203efb7; continue;
 }
 0x1203efb7 => {
  { cpu.and8((cpu.eax as u8), 0x4u8); }
  if cpu.zf { pc = 0x1203efc2; continue; }
  pc = 0x1203efbb; continue;
 }
 0x1203efbb => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)) | 0x8u32; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x1203efc2; continue;
 }
 0x1203efc2 => {
  { cpu.and8((cpu.eax as u8), 0x8u8); }
  if cpu.zf { pc = 0x1203efcd; continue; }
  pc = 0x1203efc6; continue;
 }
 0x1203efc6 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)) | 0x4u32; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x1203efcd; continue;
 }
 0x1203efcd => {
  { cpu.and8((cpu.eax as u8), 0x10u8); }
  if cpu.zf { pc = 0x1203efd7; continue; }
  pc = 0x1203efd1; continue;
 }
 0x1203efd1 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)) | cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x1203efd7; continue;
 }
 0x1203efd7 => {
  { cpu.and8((cpu.eax as u8), 0x20u8); }
  if cpu.zf { pc = 0x1203efe1; continue; }
  pc = 0x1203efdb; continue;
 }
 0x1203efdb => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)) | cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x1203efe1; continue;
 }
 0x1203efe1 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0xc00u32; cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.eax, cpu.ecx); cpu.eax = v; }
  if cpu.zf { pc = 0x1203f020; continue; }
  pc = 0x1203efec; continue;
 }
 0x1203efec => {
  { cpu.sub32(cpu.eax, 0x400u32); }
  if cpu.zf { pc = 0x1203f012; continue; }
  pc = 0x1203eff3; continue;
 }
 0x1203eff3 => {
  { cpu.sub32(cpu.eax, 0x800u32); }
  if cpu.zf { pc = 0x1203f006; continue; }
  pc = 0x1203effa; continue;
 }
 0x1203effa => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.zf { pc = 0x1203f026; continue; }
  pc = 0x1203effe; continue;
 }
 0x1203effe => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) | 0x3u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1203f026; continue;
 }
 0x1203f006 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0xfffffffeu32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx | cpu.edi; cpu.ecx = v; }
  pc = 0x1203f01c; continue;
 }
 0x1203f012 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0xfffffffdu32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx | cpu.ebx; cpu.ecx = v; }
  pc = 0x1203f01c; continue;
 }
 0x1203f01c => {
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1203f026; continue;
 }
 0x1203f020 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) & 0xfffffffcu32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1203f026; continue;
 }
 0x1203f026 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x300u32; cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.eax, cpu.ecx); cpu.eax = v; }
  if cpu.zf { pc = 0x1203f051; continue; }
  pc = 0x1203f031; continue;
 }
 0x1203f031 => {
  { cpu.sub32(cpu.eax, 0x200u32); }
  if cpu.zf { pc = 0x1203f044; continue; }
  pc = 0x1203f038; continue;
 }
 0x1203f038 => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.zf { pc = 0x1203f05e; continue; }
  pc = 0x1203f03c; continue;
 }
 0x1203f03c => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) & 0xffffffe3u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1203f05e; continue;
 }
 0x1203f044 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0xffffffe7u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx | 0x4u32; cpu.ecx = v; }
  pc = 0x1203f05c; continue;
 }
 0x1203f051 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0xffffffebu32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx | 0x8u32; cpu.ecx = v; }
  pc = 0x1203f05c; continue;
 }
 0x1203f05c => {
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1203f05e; continue;
 }
 0x1203f05e => {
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
  cpu.push(0x1203f0bc); f_1203f3b4(cpu);
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x12041004u32); cpu.push(0x1203f0cc); cpu.call(t);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.eax)), 0x10u8); }
  if cpu.zf { pc = 0x1203f0d8; continue; }
  pc = 0x1203f0d5; continue;
 }
 0x1203f0d5 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) & 0xfffffffeu32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x1203f0d8; continue;
 }
 0x1203f0d8 => {
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.eax)), 0x8u8); }
  if cpu.zf { pc = 0x1203f0e1; continue; }
  pc = 0x1203f0de; continue;
 }
 0x1203f0de => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) & 0xfffffffbu32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x1203f0e1; continue;
 }
 0x1203f0e1 => {
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.eax)), 0x4u8); }
  if cpu.zf { pc = 0x1203f0ea; continue; }
  pc = 0x1203f0e7; continue;
 }
 0x1203f0e7 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) & 0xfffffff7u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x1203f0ea; continue;
 }
 0x1203f0ea => {
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.eax)), 0x2u8); }
  if cpu.zf { pc = 0x1203f0f3; continue; }
  pc = 0x1203f0f0; continue;
 }
 0x1203f0f0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) & 0xffffffefu32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x1203f0f3; continue;
 }
 0x1203f0f3 => {
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.eax)), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x1203f0fb; continue; }
  pc = 0x1203f0f8; continue;
 }
 0x1203f0f8 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) & 0xffffffdfu32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x1203f0fb; continue;
 }
 0x1203f0fb => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = 0xfffff3ffu32; cpu.edx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { let v: u32 = cpu.sub32(cpu.ecx, 0x0u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x1203f12f; continue; }
  pc = 0x1203f10a; continue;
 }
 0x1203f10a => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if cpu.zf { pc = 0x1203f123; continue; }
  pc = 0x1203f10d; continue;
 }
 0x1203f10d => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if cpu.zf { pc = 0x1203f119; continue; }
  pc = 0x1203f110; continue;
 }
 0x1203f110 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { pc = 0x1203f131; continue; }
  pc = 0x1203f113; continue;
 }
 0x1203f113 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)) | 0xcu8; cpu.w8(0x1u32.wrapping_add(cpu.esi), v); }
  pc = 0x1203f131; continue;
 }
 0x1203f119 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u8 = ((cpu.ecx >> 8) as u8) & 0xfbu8; cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = ((cpu.ecx >> 8) as u8) | 0x8u8; cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  pc = 0x1203f12b; continue;
 }
 0x1203f123 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u8 = ((cpu.ecx >> 8) as u8) & 0xf7u8; cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = ((cpu.ecx >> 8) as u8) | 0x4u8; cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  pc = 0x1203f12b; continue;
 }
 0x1203f12b => {
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x1203f131; continue;
 }
 0x1203f12f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) & cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x1203f131; continue;
 }
 0x1203f131 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x7u32; cpu.ecx = v; }
  { let v: u32 = cpu.sub32(cpu.ecx, 0x0u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x1203f151; continue; }
  pc = 0x1203f13e; continue;
 }
 0x1203f13e => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if cpu.zf { pc = 0x1203f148; continue; }
  pc = 0x1203f141; continue;
 }
 0x1203f141 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { pc = 0x1203f15a; continue; }
  pc = 0x1203f144; continue;
 }
 0x1203f144 => {
  { let v: u32 = cpu.and32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x1203f15a; continue;
 }
 0x1203f148 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & cpu.edx; cpu.ecx = v; }
  { let v: u8 = cpu.or8(((cpu.ecx >> 8) as u8), 0x2u8); cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  pc = 0x1203f158; continue;
 }
 0x1203f151 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & cpu.edx; cpu.ecx = v; }
  { let v: u8 = cpu.or8(((cpu.ecx >> 8) as u8), 0x3u8); cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  pc = 0x1203f158; continue;
 }
 0x1203f158 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x1203f15a; continue;
 }
 0x1203f15a => {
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
pub fn f_1203f164(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f164); }
 let mut pc: u32 = 0x1203f164;
 loop { match pc {
 0x1203f164 => {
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
  if cpu.zf { pc = 0x1203f18f; continue; }
  pc = 0x1203f17b; continue;
 }
 0x1203f17b => {
  { cpu.and8(cpu.r8(0x10u32.wrapping_add(cpu.ebp)), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x1203f18f; continue; }
  pc = 0x1203f180; continue;
 }
 0x1203f180 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1203f186); f_1203f3e6(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.edi & 0xfffffff7u32; cpu.edi = v; }
  pc = 0x1203f359; continue;
 }
 0x1203f18f => {
  { cpu.and8((cpu.eax as u8), 0x4u8); }
  if cpu.zf { pc = 0x1203f1a9; continue; }
  pc = 0x1203f193; continue;
 }
 0x1203f193 => {
  { cpu.and8(cpu.r8(0x10u32.wrapping_add(cpu.ebp)), 0x4u8); }
  if cpu.zf { pc = 0x1203f1a9; continue; }
  pc = 0x1203f199; continue;
 }
 0x1203f199 => {
  { let v = 0x4u32; cpu.push(v); }
  cpu.push(0x1203f1a0); f_1203f3e6(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.edi & 0xfffffffbu32; cpu.edi = v; }
  pc = 0x1203f359; continue;
 }
 0x1203f1a9 => {
  { cpu.and8((cpu.ebx as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x1203f283; continue; }
  pc = 0x1203f1b1; continue;
 }
 0x1203f1b1 => {
  { cpu.and8(cpu.r8(0x10u32.wrapping_add(cpu.ebp)), 0x8u8); }
  if cpu.zf { pc = 0x1203f283; continue; }
  pc = 0x1203f1bb; continue;
 }
 0x1203f1bb => {
  { let v = 0x8u32; cpu.push(v); }
  cpu.push(0x1203f1c2); f_1203f3e6(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = 0xc00u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, cpu.eax); cpu.ecx = v; }
  if cpu.zf { pc = 0x1203f25b; continue; }
  pc = 0x1203f1d3; continue;
 }
 0x1203f1d3 => {
  { cpu.sub32(cpu.ecx, 0x400u32); }
  if cpu.zf { pc = 0x1203f233; continue; }
  pc = 0x1203f1db; continue;
 }
 0x1203f1db => {
  { cpu.sub32(cpu.ecx, 0x800u32); }
  if cpu.zf { pc = 0x1203f20b; continue; }
  pc = 0x1203f1e3; continue;
 }
 0x1203f1e3 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if !cpu.zf { pc = 0x1203f27b; continue; }
  pc = 0x1203f1eb; continue;
 }
 0x1203f1eb => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.rf64(0x0u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x12041448u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.rf64(0x1204b850u32); cpu.fpush(v); }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if (!cpu.cf && !cpu.zf) { pc = 0x1203f203; continue; }
  pc = 0x1203f201; continue;
 }
 0x1203f201 => {
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  pc = 0x1203f203; continue;
 }
 0x1203f203 => {
  { let v = cpu.st(0); cpu.wf64(0xfffffff4u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf64(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  pc = 0x1203f279; continue;
 }
 0x1203f20b => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.rf64(0x0u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x12041448u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if (cpu.cf || cpu.zf) { pc = 0x1203f223; continue; }
  pc = 0x1203f21b; continue;
 }
 0x1203f21b => {
  { let v = cpu.rf64(0x1204b840u32); cpu.fpush(v); }
  pc = 0x1203f22b; continue;
 }
 0x1203f223 => {
  { let v = cpu.rf64(0x1204b850u32); cpu.fpush(v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  pc = 0x1203f22b; continue;
 }
 0x1203f22b => {
  { let v = cpu.st(0); cpu.wf64(0xfffffff4u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf64(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  pc = 0x1203f279; continue;
 }
 0x1203f233 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.rf64(0x0u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x12041448u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if (cpu.cf || cpu.zf) { pc = 0x1203f24b; continue; }
  pc = 0x1203f243; continue;
 }
 0x1203f243 => {
  { let v = cpu.rf64(0x1204b850u32); cpu.fpush(v); }
  pc = 0x1203f253; continue;
 }
 0x1203f24b => {
  { let v = cpu.rf64(0x1204b840u32); cpu.fpush(v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  pc = 0x1203f253; continue;
 }
 0x1203f253 => {
  { let v = cpu.st(0); cpu.wf64(0xfffffff4u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf64(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  pc = 0x1203f279; continue;
 }
 0x1203f25b => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.rf64(0x0u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x12041448u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.rf64(0x1204b840u32); cpu.fpush(v); }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if (!cpu.cf && !cpu.zf) { pc = 0x1203f273; continue; }
  pc = 0x1203f271; continue;
 }
 0x1203f271 => {
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  pc = 0x1203f273; continue;
 }
 0x1203f273 => {
  { let v = cpu.st(0); cpu.wf64(0xfffffff4u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf64(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  pc = 0x1203f279; continue;
 }
 0x1203f279 => {
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.ecx), v); cpu.fpop(); }
  pc = 0x1203f27b; continue;
 }
 0x1203f27b => {
  { let v: u32 = cpu.edi & 0xfffffffeu32; cpu.edi = v; }
  pc = 0x1203f359; continue;
 }
 0x1203f283 => {
  { cpu.and8((cpu.eax as u8), 0x2u8); }
  if cpu.zf { pc = 0x1203f359; continue; }
  pc = 0x1203f28b; continue;
 }
 0x1203f28b => {
  { cpu.and8(cpu.r8(0x10u32.wrapping_add(cpu.ebp)), 0x10u8); }
  if cpu.zf { pc = 0x1203f359; continue; }
  pc = 0x1203f295; continue;
 }
 0x1203f295 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { cpu.and8((cpu.eax as u8), 0x10u8); }
  if cpu.zf { pc = 0x1203f29e; continue; }
  pc = 0x1203f29c; continue;
 }
 0x1203f29c => {
  { let v: u32 = cpu.ebx; cpu.esi = v; }
  pc = 0x1203f29e; continue;
 }
 0x1203f29e => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.rf64(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf64(0xfffffff4u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf64(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x12041448u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if cpu.zf { pc = 0x1203f347; continue; }
  pc = 0x1203f2b8; continue;
 }
 0x1203f2b8 => {
  { let v = cpu.rf64(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1203f2c9); f_1203dafe(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0xfffffff4u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = 0xfffffa00u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0xfffffbceu32); }
  if (cpu.sf == cpu.of) { pc = 0x1203f2e9; continue; }
  pc = 0x1203f2e0; continue;
 }
 0x1203f2e0 => {
  { cpu.fpush(0.0); }
  { let v: u32 = cpu.ebx; cpu.esi = v; }
  { let v = cpu.st(0); cpu.wf64(0xfffffff4u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  pc = 0x1203f33d; continue;
 }
 0x1203f2e9 => {
  { let v = cpu.rf64(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x12041448u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if !cpu.cf { pc = 0x1203f2fb; continue; }
  pc = 0x1203f2f7; continue;
 }
 0x1203f2f7 => {
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  pc = 0x1203f2fd; continue;
 }
 0x1203f2fb => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  pc = 0x1203f2fd; continue;
 }
 0x1203f2fd => {
  { let v: u8 = cpu.r8(0xfffffffau32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0xfu32; cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) | 0x10u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0xfffffffau32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xfffffc03u32; cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1203f331; continue; }
  pc = 0x1203f312; continue;
 }
 0x1203f312 => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ecx); cpu.eax = v; }
  pc = 0x1203f314; continue;
 }
 0x1203f314 => {
  { cpu.and8(cpu.r8(0xfffffff4u32.wrapping_add(cpu.ebp)), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x1203f31f; continue; }
  pc = 0x1203f319; continue;
 }
 0x1203f319 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x1203f31f; continue; }
  pc = 0x1203f31d; continue;
 }
 0x1203f31d => {
  { let v: u32 = cpu.ebx; cpu.esi = v; }
  pc = 0x1203f31f; continue;
 }
 0x1203f31f => {
  { let v: u32 = cpu.shr32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)), 1u32); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { cpu.and8(cpu.r8(0xfffffff8u32.wrapping_add(cpu.ebp)), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x1203f32b; continue; }
  pc = 0x1203f327; continue;
 }
 0x1203f327 => {
  { let v: u8 = cpu.r8(0xfffffff7u32.wrapping_add(cpu.ebp)) | 0x80u8; cpu.w8(0xfffffff7u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203f32b; continue;
 }
 0x1203f32b => {
  { let v: u32 = cpu.shr32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), 1u32); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x1203f314; continue; }
  pc = 0x1203f331; continue;
 }
 0x1203f331 => {
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x1203f33d; continue; }
  pc = 0x1203f335; continue;
 }
 0x1203f335 => {
  { let v = cpu.rf64(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf64(0xfffffff4u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  pc = 0x1203f33d; continue;
 }
 0x1203f33d => {
  { let v = cpu.rf64(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  pc = 0x1203f349; continue;
 }
 0x1203f347 => {
  { let v: u32 = cpu.ebx; cpu.esi = v; }
  pc = 0x1203f349; continue;
 }
 0x1203f349 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  if cpu.zf { pc = 0x1203f356; continue; }
  pc = 0x1203f34e; continue;
 }
 0x1203f34e => {
  { let v = 0x10u32; cpu.push(v); }
  cpu.push(0x1203f355); f_1203f3e6(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1203f356; continue;
 }
 0x1203f356 => {
  { let v: u32 = cpu.edi & 0xfffffffdu32; cpu.edi = v; }
  pc = 0x1203f359; continue;
 }
 0x1203f359 => {
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.ebp)), 0x10u8); }
  if cpu.zf { pc = 0x1203f370; continue; }
  pc = 0x1203f35f; continue;
 }
 0x1203f35f => {
  { cpu.and8(cpu.r8(0x10u32.wrapping_add(cpu.ebp)), 0x20u8); }
  if cpu.zf { pc = 0x1203f370; continue; }
  pc = 0x1203f365; continue;
 }
 0x1203f365 => {
  { let v = 0x20u32; cpu.push(v); }
  cpu.push(0x1203f36c); f_1203f3e6(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.edi & 0xffffffefu32; cpu.edi = v; }
  pc = 0x1203f370; continue;
 }
 0x1203f370 => {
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
pub fn f_1203f37b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f37b); }
 let mut pc: u32 = 0x1203f37b;
 loop { match pc {
 0x1203f37b => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.zf { pc = 0x1203f397; continue; }
  pc = 0x1203f384; continue;
 }
 0x1203f384 => {
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1203f3a2; continue; }
  pc = 0x1203f386; continue;
 }
 0x1203f386 => {
  { cpu.sub32(cpu.eax, 0x3u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1203f3a2; continue; }
  pc = 0x1203f38b; continue;
 }
 0x1203f38b => {
  cpu.push(0x1203f390); f_1203c507(cpu);
  { let v: u32 = 0x22u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203f397 => {
  cpu.push(0x1203f39c); f_1203c507(cpu);
  { let v: u32 = 0x21u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1203f3a2; continue;
 }
 0x1203f3a2 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f3a3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f3a3); }
 let mut pc: u32 = 0x1203f3a3;
 loop { match pc {
 0x1203f3a3 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f3a6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f3a6); }
 let mut pc: u32 = 0x1203f3a6;
 loop { match pc {
 0x1203f3a6 => {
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
pub fn f_1203f3b4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f3b4); }
 let mut pc: u32 = 0x1203f3b4;
 loop { match pc {
 0x1203f3b4 => {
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
pub fn f_1203f3c3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f3c3); }
 let mut pc: u32 = 0x1203f3c3;
 loop { match pc {
 0x1203f3c3 => {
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
pub fn f_1203f3e6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f3e6); }
 let mut pc: u32 = 0x1203f3e6;
 loop { match pc {
 0x1203f3e6 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), 0x1u8); }
  if cpu.zf { pc = 0x1203f3fd; continue; }
  pc = 0x1203f3f3; continue;
 }
 0x1203f3f3 => {
  { let v = cpu.rf80(0x1204bb3cu32); cpu.fpush(v); }
  { let v = cpu.fi32(cpu.st(0)); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  {  }
  pc = 0x1203f3fd; continue;
 }
 0x1203f3fd => {
  { cpu.and8((cpu.ecx as u8), 0x8u8); }
  if cpu.zf { pc = 0x1203f412; continue; }
  pc = 0x1203f402; continue;
 }
 0x1203f402 => {
  {  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = cpu.rf80(0x1204bb3cu32); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf64(0xfffffff8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  {  }
  {  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  pc = 0x1203f412; continue;
 }
 0x1203f412 => {
  { cpu.and8((cpu.ecx as u8), 0x10u8); }
  if cpu.zf { pc = 0x1203f421; continue; }
  pc = 0x1203f417; continue;
 }
 0x1203f417 => {
  { let v = cpu.rf80(0x1204bb48u32); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf64(0xfffffff8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  {  }
  pc = 0x1203f421; continue;
 }
 0x1203f421 => {
  { cpu.and8((cpu.ecx as u8), 0x4u8); }
  if cpu.zf { pc = 0x1203f42f; continue; }
  pc = 0x1203f426; continue;
 }
 0x1203f426 => {
  { cpu.fpush(0.0); }
  { cpu.fpush(1.0); }
  { let v = cpu.st(0) / cpu.st(1); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  {  }
  pc = 0x1203f42f; continue;
 }
 0x1203f42f => {
  { cpu.and8((cpu.ecx as u8), 0x20u8); }
  if cpu.zf { pc = 0x1203f43a; continue; }
  pc = 0x1203f434; continue;
 }
 0x1203f434 => {
  { cpu.fpush(std::f64::consts::PI); }
  { let v = cpu.st(0); cpu.wf64(0xfffffff8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  {  }
  pc = 0x1203f43a; continue;
 }
 0x1203f43a => {
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f43c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f43c); }
 let mut pc: u32 = 0x1203f43c;
 loop { match pc {
 0x1203f43c => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { let v: u32 = 0x8000u32; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x123509e0u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x80u32; cpu.eax = v; }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.esp)), cpu.esi); }
  if !cpu.zf { pc = 0x1203f472; continue; }
  pc = 0x1203f46d; continue;
 }
 0x1203f46d => {
  { let v: u8 = (cpu.ecx as u8) & 0x7fu8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  pc = 0x1203f47f; continue;
 }
 0x1203f472 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.esp)), 0x4000u32); }
  if !cpu.zf { pc = 0x1203f48d; continue; }
  pc = 0x1203f47c; continue;
 }
 0x1203f47c => {
  { let v: u8 = (cpu.ecx as u8) | 0x80u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  pc = 0x1203f47f; continue;
 }
 0x1203f47f => {
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u16 = (cpu.eax as u16) & 0xc000u16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203f48d => {
  cpu.push(0x1203f492); f_1203c507(cpu);
  { let v: u32 = 0x16u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f4a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f4a0); }
 let mut pc: u32 = 0x1203f4a0;
 loop { match pc {
 0x1203f4a0 => {
  pc = cpu.r32(0x12041090u32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f4b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f4b0); }
 let mut pc: u32 = 0x1203f4b0;
 loop { match pc {
 0x1203f4b0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1202bad0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f4b8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f4b8); }
 let mut pc: u32 = 0x1203f4b8;
 loop { match pc {
 0x12034168 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1203418e); f_12035d22(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203f4b8 => {
  { let v: u32 = 0x12041c58u32; cpu.eax = v; }
  pc = 0x12034168; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f4d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f4d0); }
 let mut pc: u32 = 0x1203f4d0;
 loop { match pc {
 0x1203f4d0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1202bad0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f4d8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f4d8); }
 let mut pc: u32 = 0x1203f4d8;
 loop { match pc {
 0x12034168 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1203418e); f_12035d22(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203f4d8 => {
  { let v: u32 = 0x12041c80u32; cpu.eax = v; }
  pc = 0x12034168; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f4f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f4f0); }
 let mut pc: u32 = 0x1203f4f0;
 loop { match pc {
 0x1203f4f0 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_12007180(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f4f8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f4f8); }
 let mut pc: u32 = 0x1203f4f8;
 loop { match pc {
 0x12034168 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1203418e); f_12035d22(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203f4f8 => {
  { let v: u32 = 0x12041ca8u32; cpu.eax = v; }
  pc = 0x12034168; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f510(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f510); }
 let mut pc: u32 = 0x1203f510;
 loop { match pc {
 0x1203f510 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1202bad0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f518(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f518); }
 let mut pc: u32 = 0x1203f518;
 loop { match pc {
 0x12034168 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1203418e); f_12035d22(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203f518 => {
  { let v: u32 = 0x12041cd0u32; cpu.eax = v; }
  pc = 0x12034168; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f530(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f530); }
 let mut pc: u32 = 0x1203f530;
 loop { match pc {
 0x1203f530 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_12031100(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f538(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f538); }
 let mut pc: u32 = 0x1203f538;
 loop { match pc {
 0x1203f538 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x8u32); cpu.ecx = v; }
  f_12008c30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f543(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f543); }
 let mut pc: u32 = 0x1203f543;
 loop { match pc {
 0x1203f543 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x68cu32); cpu.ecx = v; }
  f_1200ed10(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f551(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f551); }
 let mut pc: u32 = 0x1203f551;
 loop { match pc {
 0x1203f551 => {
  { let v = 0x1200ed10u32; cpu.push(v); }
  { let v = 0x400u32; cpu.push(v); }
  { let v = 0x438u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0xac8u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203f56e); f_120345fa(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f56f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f56f); }
 let mut pc: u32 = 0x1203f56f;
 loop { match pc {
 0x1203f56f => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x10eaccu32); cpu.ecx = v; }
  f_1201edb0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f57d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f57d); }
 let mut pc: u32 = 0x1203f57d;
 loop { match pc {
 0x1203f57d => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_12010060(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f585(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f585); }
 let mut pc: u32 = 0x1203f585;
 loop { match pc {
 0x1203f585 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1202bad0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f58d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f58d); }
 let mut pc: u32 = 0x1203f58d;
 loop { match pc {
 0x1203f58d => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x10u32); cpu.ecx = v; }
  f_1200e510(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f598(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f598); }
 let mut pc: u32 = 0x1203f598;
 loop { match pc {
 0x1203f598 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1202bad0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f5a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f5a0); }
 let mut pc: u32 = 0x1203f5a0;
 loop { match pc {
 0x1203f5a0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xa4u32); cpu.ecx = v; }
  f_12007180(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f5ae(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f5ae); }
 let mut pc: u32 = 0x1203f5ae;
 loop { match pc {
 0x1203f5ae => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xf8u32); cpu.ecx = v; }
  f_12007180(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f5bc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f5bc); }
 let mut pc: u32 = 0x1203f5bc;
 loop { match pc {
 0x1203f5bc => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xfcu32); cpu.ecx = v; }
  f_12007180(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f5ca(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f5ca); }
 let mut pc: u32 = 0x1203f5ca;
 loop { match pc {
 0x1203f5ca => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x100u32); cpu.ecx = v; }
  f_12007180(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f5d8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f5d8); }
 let mut pc: u32 = 0x1203f5d8;
 loop { match pc {
 0x1203f5d8 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_12008e20(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f5e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f5e0); }
 let mut pc: u32 = 0x1203f5e0;
 loop { match pc {
 0x1203f5e0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x418u32); cpu.ecx = v; }
  f_1201ec00(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f5ee(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f5ee); }
 let mut pc: u32 = 0x1203f5ee;
 loop { match pc {
 0x1203f5ee => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x424u32); cpu.ecx = v; }
  f_1201ec00(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f5fc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f5fc); }
 let mut pc: u32 = 0x1203f5fc;
 loop { match pc {
 0x1203f5fc => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x430u32); cpu.ecx = v; }
  f_1200e510(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f60a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f60a); }
 let mut pc: u32 = 0x1203f60a;
 loop { match pc {
 0x1203f60a => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x628u32); cpu.ecx = v; }
  f_12007180(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f618(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f618); }
 let mut pc: u32 = 0x1203f618;
 loop { match pc {
 0x1203f618 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x62cu32); cpu.ecx = v; }
  f_12007180(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f626(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f626); }
 let mut pc: u32 = 0x1203f626;
 loop { match pc {
 0x1203f626 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x630u32); cpu.ecx = v; }
  f_12007180(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f634(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f634); }
 let mut pc: u32 = 0x1203f634;
 loop { match pc {
 0x1203f634 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x644u32); cpu.ecx = v; }
  f_12007180(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f642(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f642); }
 let mut pc: u32 = 0x1203f642;
 loop { match pc {
 0x12034168 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1203418e); f_12035d22(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203f642 => {
  { let v: u32 = 0x12041cf8u32; cpu.eax = v; }
  pc = 0x12034168; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f650(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f650); }
 let mut pc: u32 = 0x1203f650;
 loop { match pc {
 0x1203f650 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_12008e20(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f658(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f658); }
 let mut pc: u32 = 0x1203f658;
 loop { match pc {
 0x1203f658 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x418u32); cpu.ecx = v; }
  f_1201ec00(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f666(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f666); }
 let mut pc: u32 = 0x1203f666;
 loop { match pc {
 0x1203f666 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x424u32); cpu.ecx = v; }
  f_1201ec00(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f674(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f674); }
 let mut pc: u32 = 0x1203f674;
 loop { match pc {
 0x1203f674 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x430u32); cpu.ecx = v; }
  f_1200e510(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f682(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f682); }
 let mut pc: u32 = 0x1203f682;
 loop { match pc {
 0x1203f682 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x628u32); cpu.ecx = v; }
  f_12007180(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f690(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f690); }
 let mut pc: u32 = 0x1203f690;
 loop { match pc {
 0x1203f690 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x62cu32); cpu.ecx = v; }
  f_12007180(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f69e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f69e); }
 let mut pc: u32 = 0x1203f69e;
 loop { match pc {
 0x1203f69e => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x630u32); cpu.ecx = v; }
  f_12007180(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f6ac(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f6ac); }
 let mut pc: u32 = 0x1203f6ac;
 loop { match pc {
 0x1203f6ac => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x644u32); cpu.ecx = v; }
  f_12007180(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f6ba(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f6ba); }
 let mut pc: u32 = 0x1203f6ba;
 loop { match pc {
 0x1203f6ba => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1202bad0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f6c2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f6c2); }
 let mut pc: u32 = 0x1203f6c2;
 loop { match pc {
 0x1203f6c2 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xa4u32); cpu.ecx = v; }
  f_12007180(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f6d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f6d0); }
 let mut pc: u32 = 0x1203f6d0;
 loop { match pc {
 0x1203f6d0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xf8u32); cpu.ecx = v; }
  f_12007180(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f6de(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f6de); }
 let mut pc: u32 = 0x1203f6de;
 loop { match pc {
 0x1203f6de => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xfcu32); cpu.ecx = v; }
  f_12007180(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f6ec(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f6ec); }
 let mut pc: u32 = 0x1203f6ec;
 loop { match pc {
 0x1203f6ec => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x100u32); cpu.ecx = v; }
  f_12007180(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f6fa(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f6fa); }
 let mut pc: u32 = 0x1203f6fa;
 loop { match pc {
 0x1203f6fa => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_12010060(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f702(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f702); }
 let mut pc: u32 = 0x1203f702;
 loop { match pc {
 0x12034168 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1203418e); f_12035d22(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203f702 => {
  { let v: u32 = 0x12041dc0u32; cpu.eax = v; }
  pc = 0x12034168; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f710(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f710); }
 let mut pc: u32 = 0x1203f710;
 loop { match pc {
 0x1203f710 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_12010060(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f718(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f718); }
 let mut pc: u32 = 0x1203f718;
 loop { match pc {
 0x12034168 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1203418e); f_12035d22(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203f718 => {
  { let v: u32 = 0x12041e50u32; cpu.eax = v; }
  pc = 0x12034168; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f730(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f730); }
 let mut pc: u32 = 0x1203f730;
 loop { match pc {
 0x1203f730 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203f739); f_1202ba70(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f73b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f73b); }
 let mut pc: u32 = 0x1203f73b;
 loop { match pc {
 0x12034168 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1203418e); f_12035d22(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203f73b => {
  { let v: u32 = 0x12041e78u32; cpu.eax = v; }
  pc = 0x12034168; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f750(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f750); }
 let mut pc: u32 = 0x1203f750;
 loop { match pc {
 0x1203f750 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_12031100(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f758(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f758); }
 let mut pc: u32 = 0x1203f758;
 loop { match pc {
 0x1203f758 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_12010060(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f760(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f760); }
 let mut pc: u32 = 0x1203f760;
 loop { match pc {
 0x1203f760 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_12008e20(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f768(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f768); }
 let mut pc: u32 = 0x1203f768;
 loop { match pc {
 0x1203f768 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x418u32); cpu.ecx = v; }
  f_1201ec00(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f776(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f776); }
 let mut pc: u32 = 0x1203f776;
 loop { match pc {
 0x1203f776 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x424u32); cpu.ecx = v; }
  f_1201ec00(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f784(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f784); }
 let mut pc: u32 = 0x1203f784;
 loop { match pc {
 0x1203f784 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x430u32); cpu.ecx = v; }
  f_1200e510(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f792(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f792); }
 let mut pc: u32 = 0x1203f792;
 loop { match pc {
 0x1203f792 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x628u32); cpu.ecx = v; }
  f_12007180(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f7a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f7a0); }
 let mut pc: u32 = 0x1203f7a0;
 loop { match pc {
 0x1203f7a0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x62cu32); cpu.ecx = v; }
  f_12007180(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f7ae(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f7ae); }
 let mut pc: u32 = 0x1203f7ae;
 loop { match pc {
 0x1203f7ae => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x630u32); cpu.ecx = v; }
  f_12007180(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f7bc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f7bc); }
 let mut pc: u32 = 0x1203f7bc;
 loop { match pc {
 0x1203f7bc => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x644u32); cpu.ecx = v; }
  f_12007180(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f7ca(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f7ca); }
 let mut pc: u32 = 0x1203f7ca;
 loop { match pc {
 0x1203f7ca => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x8u32); cpu.ecx = v; }
  f_12008c30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f7d5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f7d5); }
 let mut pc: u32 = 0x1203f7d5;
 loop { match pc {
 0x1203f7d5 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1202bad0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f7dd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f7dd); }
 let mut pc: u32 = 0x1203f7dd;
 loop { match pc {
 0x1203f7dd => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x10u32); cpu.ecx = v; }
  f_1200e510(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f7e8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f7e8); }
 let mut pc: u32 = 0x1203f7e8;
 loop { match pc {
 0x1203f7e8 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x68cu32); cpu.ecx = v; }
  f_1200ed10(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f7f6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f7f6); }
 let mut pc: u32 = 0x1203f7f6;
 loop { match pc {
 0x1203f7f6 => {
  { let v = 0x1200ed10u32; cpu.push(v); }
  { let v = 0x400u32; cpu.push(v); }
  { let v = 0x438u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0xac8u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203f813); f_120345fa(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f814(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f814); }
 let mut pc: u32 = 0x1203f814;
 loop { match pc {
 0x1203f814 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x10eaccu32); cpu.ecx = v; }
  f_1201edb0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f822(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f822); }
 let mut pc: u32 = 0x1203f822;
 loop { match pc {
 0x1203f822 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_12010060(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f82a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f82a); }
 let mut pc: u32 = 0x1203f82a;
 loop { match pc {
 0x1203f82a => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x10eae0u32); cpu.ecx = v; }
  f_1200b890(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f838(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f838); }
 let mut pc: u32 = 0x1203f838;
 loop { match pc {
 0x12034168 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1203418e); f_12035d22(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203f838 => {
  { let v: u32 = 0x12041ea0u32; cpu.eax = v; }
  pc = 0x12034168; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f850(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f850); }
 let mut pc: u32 = 0x1203f850;
 loop { match pc {
 0x1203f850 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_12010060(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f858(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f858); }
 let mut pc: u32 = 0x1203f858;
 loop { match pc {
 0x12034168 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1203418e); f_12035d22(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203f858 => {
  { let v: u32 = 0x12041f50u32; cpu.eax = v; }
  pc = 0x12034168; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f870(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f870); }
 let mut pc: u32 = 0x1203f870;
 loop { match pc {
 0x1203f870 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203f879); f_1202ba70(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f87b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f87b); }
 let mut pc: u32 = 0x1203f87b;
 loop { match pc {
 0x1203f87b => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203f884); f_1202dba0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f886(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f886); }
 let mut pc: u32 = 0x1203f886;
 loop { match pc {
 0x12034168 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1203418e); f_12035d22(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203f886 => {
  { let v: u32 = 0x12041f78u32; cpu.eax = v; }
  pc = 0x12034168; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f890(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f890); }
 let mut pc: u32 = 0x1203f890;
 loop { match pc {
 0x1203f890 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203f899); f_1202dba0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f89b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f89b); }
 let mut pc: u32 = 0x1203f89b;
 loop { match pc {
 0x1203f89b => {
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203f8a4); f_120344ae(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f8a6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f8a6); }
 let mut pc: u32 = 0x1203f8a6;
 loop { match pc {
 0x1203f8a6 => {
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_12008790(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f8ae(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f8ae); }
 let mut pc: u32 = 0x1203f8ae;
 loop { match pc {
 0x1203f8ae => {
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1202bad0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f8b6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f8b6); }
 let mut pc: u32 = 0x1203f8b6;
 loop { match pc {
 0x12034168 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1203418e); f_12035d22(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203f8b6 => {
  { let v: u32 = 0x12041fa8u32; cpu.eax = v; }
  pc = 0x12034168; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f8c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f8c0); }
 let mut pc: u32 = 0x1203f8c0;
 loop { match pc {
 0x1203f8c0 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_12007180(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f8c8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f8c8); }
 let mut pc: u32 = 0x1203f8c8;
 loop { match pc {
 0x12034168 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1203418e); f_12035d22(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203f8c8 => {
  { let v: u32 = 0x12041fe8u32; cpu.eax = v; }
  pc = 0x12034168; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f8e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f8e0); }
 let mut pc: u32 = 0x1203f8e0;
 loop { match pc {
 0x1203f8e0 => {
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203f8e9); f_120344ae(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f8eb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f8eb); }
 let mut pc: u32 = 0x1203f8eb;
 loop { match pc {
 0x1203f8eb => {
  { let v: u32 = cpu.r32(0xffffffc8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203f8f4); f_120344ae(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f8f6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f8f6); }
 let mut pc: u32 = 0x1203f8f6;
 loop { match pc {
 0x1203f8f6 => {
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203f8ff); f_120344ae(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f901(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f901); }
 let mut pc: u32 = 0x1203f901;
 loop { match pc {
 0x1203f901 => {
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_12008790(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f909(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f909); }
 let mut pc: u32 = 0x1203f909;
 loop { match pc {
 0x1203f909 => {
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_1202bad0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f911(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f911); }
 let mut pc: u32 = 0x1203f911;
 loop { match pc {
 0x12034168 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1203418e); f_12035d22(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203f911 => {
  { let v: u32 = 0x12042010u32; cpu.eax = v; }
  pc = 0x12034168; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f920(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f920); }
 let mut pc: u32 = 0x1203f920;
 loop { match pc {
 0x1203f920 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1202bad0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f928(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f928); }
 let mut pc: u32 = 0x1203f928;
 loop { match pc {
 0x12034168 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1203418e); f_12035d22(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203f928 => {
  { let v: u32 = 0x12042058u32; cpu.eax = v; }
  pc = 0x12034168; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f940(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f940); }
 let mut pc: u32 = 0x1203f940;
 loop { match pc {
 0x1203f940 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_12007180(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f948(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f948); }
 let mut pc: u32 = 0x1203f948;
 loop { match pc {
 0x12034168 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1203418e); f_12035d22(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203f948 => {
  { let v: u32 = 0x12042080u32; cpu.eax = v; }
  pc = 0x12034168; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f960(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f960); }
 let mut pc: u32 = 0x1203f960;
 loop { match pc {
 0x1203f960 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_12007180(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f968(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f968); }
 let mut pc: u32 = 0x1203f968;
 loop { match pc {
 0x12034168 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1203418e); f_12035d22(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203f968 => {
  { let v: u32 = 0x120420a8u32; cpu.eax = v; }
  pc = 0x12034168; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f980(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f980); }
 let mut pc: u32 = 0x1203f980;
 loop { match pc {
 0x1203f980 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1202bad0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f988(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f988); }
 let mut pc: u32 = 0x1203f988;
 loop { match pc {
 0x1203f988 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xa4u32); cpu.ecx = v; }
  f_12007180(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f996(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f996); }
 let mut pc: u32 = 0x1203f996;
 loop { match pc {
 0x1203f996 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xf8u32); cpu.ecx = v; }
  f_12007180(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f9a4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f9a4); }
 let mut pc: u32 = 0x1203f9a4;
 loop { match pc {
 0x1203f9a4 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xfcu32); cpu.ecx = v; }
  f_12007180(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f9b2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f9b2); }
 let mut pc: u32 = 0x1203f9b2;
 loop { match pc {
 0x1203f9b2 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x100u32); cpu.ecx = v; }
  f_12007180(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f9c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f9c0); }
 let mut pc: u32 = 0x1203f9c0;
 loop { match pc {
 0x12034168 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1203418e); f_12035d22(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203f9c0 => {
  { let v: u32 = 0x120420d0u32; cpu.eax = v; }
  pc = 0x12034168; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f9d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f9d0); }
 let mut pc: u32 = 0x1203f9d0;
 loop { match pc {
 0x1203f9d0 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_12007180(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f9d8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f9d8); }
 let mut pc: u32 = 0x1203f9d8;
 loop { match pc {
 0x12034168 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1203418e); f_12035d22(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203f9d8 => {
  { let v: u32 = 0x12042118u32; cpu.eax = v; }
  pc = 0x12034168; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f9f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f9f0); }
 let mut pc: u32 = 0x1203f9f0;
 loop { match pc {
 0x1203f9f0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1202bad0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203f9f8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203f9f8); }
 let mut pc: u32 = 0x1203f9f8;
 loop { match pc {
 0x1203f9f8 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xa4u32); cpu.ecx = v; }
  f_12007180(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203fa06(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203fa06); }
 let mut pc: u32 = 0x1203fa06;
 loop { match pc {
 0x1203fa06 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xf8u32); cpu.ecx = v; }
  f_12007180(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203fa14(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203fa14); }
 let mut pc: u32 = 0x1203fa14;
 loop { match pc {
 0x1203fa14 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xfcu32); cpu.ecx = v; }
  f_12007180(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203fa22(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203fa22); }
 let mut pc: u32 = 0x1203fa22;
 loop { match pc {
 0x1203fa22 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x100u32); cpu.ecx = v; }
  f_12007180(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203fa30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203fa30); }
 let mut pc: u32 = 0x1203fa30;
 loop { match pc {
 0x12034168 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1203418e); f_12035d22(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203fa30 => {
  { let v: u32 = 0x12042140u32; cpu.eax = v; }
  pc = 0x12034168; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203fa40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203fa40); }
 let mut pc: u32 = 0x1203fa40;
 loop { match pc {
 0x1203fa40 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1202bad0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203fa48(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203fa48); }
 let mut pc: u32 = 0x1203fa48;
 loop { match pc {
 0x1203fa48 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1202bad0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203fa50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203fa50); }
 let mut pc: u32 = 0x1203fa50;
 loop { match pc {
 0x1203fa50 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xa4u32); cpu.ecx = v; }
  f_12007180(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203fa5e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203fa5e); }
 let mut pc: u32 = 0x1203fa5e;
 loop { match pc {
 0x1203fa5e => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xf8u32); cpu.ecx = v; }
  f_12007180(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203fa6c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203fa6c); }
 let mut pc: u32 = 0x1203fa6c;
 loop { match pc {
 0x1203fa6c => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xfcu32); cpu.ecx = v; }
  f_12007180(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203fa7a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203fa7a); }
 let mut pc: u32 = 0x1203fa7a;
 loop { match pc {
 0x1203fa7a => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x100u32); cpu.ecx = v; }
  f_12007180(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203fa88(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203fa88); }
 let mut pc: u32 = 0x1203fa88;
 loop { match pc {
 0x1203fa88 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x10u32); cpu.ecx = v; }
  f_1200e510(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203fa93(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203fa93); }
 let mut pc: u32 = 0x1203fa93;
 loop { match pc {
 0x12034168 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1203418e); f_12035d22(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203fa93 => {
  { let v: u32 = 0x12042188u32; cpu.eax = v; }
  pc = 0x12034168; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203faa0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203faa0); }
 let mut pc: u32 = 0x1203faa0;
 loop { match pc {
 0x1203faa0 => {
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_12007180(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203faa8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203faa8); }
 let mut pc: u32 = 0x1203faa8;
 loop { match pc {
 0x12034168 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1203418e); f_12035d22(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203faa8 => {
  { let v: u32 = 0x120421e0u32; cpu.eax = v; }
  pc = 0x12034168; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203fac0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203fac0); }
 let mut pc: u32 = 0x1203fac0;
 loop { match pc {
 0x1203fac0 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1202bad0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203fac8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203fac8); }
 let mut pc: u32 = 0x1203fac8;
 loop { match pc {
 0x1203fac8 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x10u32); cpu.ecx = v; }
  f_1200e510(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203fad3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203fad3); }
 let mut pc: u32 = 0x1203fad3;
 loop { match pc {
 0x1203fad3 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_1202bad0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203fadb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203fadb); }
 let mut pc: u32 = 0x1203fadb;
 loop { match pc {
 0x1203fadb => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xa4u32); cpu.ecx = v; }
  f_12007180(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203fae9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203fae9); }
 let mut pc: u32 = 0x1203fae9;
 loop { match pc {
 0x1203fae9 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xf8u32); cpu.ecx = v; }
  f_12007180(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203faf7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203faf7); }
 let mut pc: u32 = 0x1203faf7;
 loop { match pc {
 0x1203faf7 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0xfcu32); cpu.ecx = v; }
  f_12007180(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203fb05(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203fb05); }
 let mut pc: u32 = 0x1203fb05;
 loop { match pc {
 0x1203fb05 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x100u32); cpu.ecx = v; }
  f_12007180(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203fb13(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203fb13); }
 let mut pc: u32 = 0x1203fb13;
 loop { match pc {
 0x12034168 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1203418e); f_12035d22(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203fb13 => {
  { let v: u32 = 0x12042208u32; cpu.eax = v; }
  pc = 0x12034168; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203fb20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203fb20); }
 let mut pc: u32 = 0x1203fb20;
 loop { match pc {
 0x1203fb20 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_12007180(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203fb28(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203fb28); }
 let mut pc: u32 = 0x1203fb28;
 loop { match pc {
 0x12034168 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1203418e); f_12035d22(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203fb28 => {
  { let v: u32 = 0x12042260u32; cpu.eax = v; }
  pc = 0x12034168; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203fb40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203fb40); }
 let mut pc: u32 = 0x1203fb40;
 loop { match pc {
 0x1203fb40 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_12007180(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203fb48(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203fb48); }
 let mut pc: u32 = 0x1203fb48;
 loop { match pc {
 0x12034168 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1203418e); f_12035d22(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203fb48 => {
  { let v: u32 = 0x12042288u32; cpu.eax = v; }
  pc = 0x12034168; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203fb60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203fb60); }
 let mut pc: u32 = 0x1203fb60;
 loop { match pc {
 0x1203fb60 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_12007180(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203fb68(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203fb68); }
 let mut pc: u32 = 0x1203fb68;
 loop { match pc {
 0x12034168 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1203418e); f_12035d22(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203fb68 => {
  { let v: u32 = 0x120422b0u32; cpu.eax = v; }
  pc = 0x12034168; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203fb80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203fb80); }
 let mut pc: u32 = 0x1203fb80;
 loop { match pc {
 0x1203fb80 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_12007180(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203fb88(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203fb88); }
 let mut pc: u32 = 0x1203fb88;
 loop { match pc {
 0x12034168 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1203418e); f_12035d22(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203fb88 => {
  { let v: u32 = 0x120422d8u32; cpu.eax = v; }
  pc = 0x12034168; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203fba0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203fba0); }
 let mut pc: u32 = 0x1203fba0;
 loop { match pc {
 0x1203fba0 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_12007180(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203fba8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203fba8); }
 let mut pc: u32 = 0x1203fba8;
 loop { match pc {
 0x12034168 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1203418e); f_12035d22(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203fba8 => {
  { let v: u32 = 0x12042300u32; cpu.eax = v; }
  pc = 0x12034168; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203fbc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203fbc0); }
 let mut pc: u32 = 0x1203fbc0;
 loop { match pc {
 0x1203fbc0 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_12007180(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203fbc8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203fbc8); }
 let mut pc: u32 = 0x1203fbc8;
 loop { match pc {
 0x12034168 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1203418e); f_12035d22(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203fbc8 => {
  { let v: u32 = 0x12042328u32; cpu.eax = v; }
  pc = 0x12034168; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203fbe0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203fbe0); }
 let mut pc: u32 = 0x1203fbe0;
 loop { match pc {
 0x1203fbe0 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_12007180(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203fbe8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203fbe8); }
 let mut pc: u32 = 0x1203fbe8;
 loop { match pc {
 0x12034168 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1203418e); f_12035d22(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203fbe8 => {
  { let v: u32 = 0x12042350u32; cpu.eax = v; }
  pc = 0x12034168; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203fc00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203fc00); }
 let mut pc: u32 = 0x1203fc00;
 loop { match pc {
 0x1203fc00 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_12007180(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203fc08(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203fc08); }
 let mut pc: u32 = 0x1203fc08;
 loop { match pc {
 0x12034168 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1203418e); f_12035d22(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203fc08 => {
  { let v: u32 = 0x12042378u32; cpu.eax = v; }
  pc = 0x12034168; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203fc20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203fc20); }
 let mut pc: u32 = 0x1203fc20;
 loop { match pc {
 0x1203fc20 => {
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_12007180(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203fc28(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203fc28); }
 let mut pc: u32 = 0x1203fc28;
 loop { match pc {
 0x12034168 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1203418e); f_12035d22(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203fc28 => {
  { let v: u32 = 0x120423a0u32; cpu.eax = v; }
  pc = 0x12034168; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203fc40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203fc40); }
 let mut pc: u32 = 0x1203fc40;
 loop { match pc {
 0x1203fc40 => {
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_12007180(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203fc48(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203fc48); }
 let mut pc: u32 = 0x1203fc48;
 loop { match pc {
 0x12034168 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1203418e); f_12035d22(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203fc48 => {
  { let v: u32 = 0x120423c8u32; cpu.eax = v; }
  pc = 0x12034168; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203fc60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203fc60); }
 let mut pc: u32 = 0x1203fc60;
 loop { match pc {
 0x1203fc60 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_12007180(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203fc68(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203fc68); }
 let mut pc: u32 = 0x1203fc68;
 loop { match pc {
 0x12034168 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1203418e); f_12035d22(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203fc68 => {
  { let v: u32 = 0x120423f0u32; cpu.eax = v; }
  pc = 0x12034168; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203fc80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203fc80); }
 let mut pc: u32 = 0x1203fc80;
 loop { match pc {
 0x1203fc80 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_12007180(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203fc88(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203fc88); }
 let mut pc: u32 = 0x1203fc88;
 loop { match pc {
 0x1203fc88 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203fc91); f_1202ba70(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203fc93(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203fc93); }
 let mut pc: u32 = 0x1203fc93;
 loop { match pc {
 0x1203fc93 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_12010060(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203fc9b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203fc9b); }
 let mut pc: u32 = 0x1203fc9b;
 loop { match pc {
 0x1203fc9b => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_12008e20(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203fca3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203fca3); }
 let mut pc: u32 = 0x1203fca3;
 loop { match pc {
 0x1203fca3 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x418u32); cpu.ecx = v; }
  f_1201ec00(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203fcb1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203fcb1); }
 let mut pc: u32 = 0x1203fcb1;
 loop { match pc {
 0x1203fcb1 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x424u32); cpu.ecx = v; }
  f_1201ec00(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203fcbf(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203fcbf); }
 let mut pc: u32 = 0x1203fcbf;
 loop { match pc {
 0x1203fcbf => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x430u32); cpu.ecx = v; }
  f_1200e510(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203fccd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203fccd); }
 let mut pc: u32 = 0x1203fccd;
 loop { match pc {
 0x1203fccd => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x628u32); cpu.ecx = v; }
  f_12007180(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203fcdb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203fcdb); }
 let mut pc: u32 = 0x1203fcdb;
 loop { match pc {
 0x1203fcdb => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x62cu32); cpu.ecx = v; }
  f_12007180(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203fce9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203fce9); }
 let mut pc: u32 = 0x1203fce9;
 loop { match pc {
 0x1203fce9 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x630u32); cpu.ecx = v; }
  f_12007180(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203fcf7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203fcf7); }
 let mut pc: u32 = 0x1203fcf7;
 loop { match pc {
 0x1203fcf7 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x644u32); cpu.ecx = v; }
  f_12007180(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203fd05(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203fd05); }
 let mut pc: u32 = 0x1203fd05;
 loop { match pc {
 0x12034168 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1203418e); f_12035d22(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203fd05 => {
  { let v: u32 = 0x12042418u32; cpu.eax = v; }
  pc = 0x12034168; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203fd10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203fd10); }
 let mut pc: u32 = 0x1203fd10;
 loop { match pc {
 0x1203fd10 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_12007180(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203fd18(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203fd18); }
 let mut pc: u32 = 0x1203fd18;
 loop { match pc {
 0x12034168 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1203418e); f_12035d22(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203fd18 => {
  { let v: u32 = 0x12042490u32; cpu.eax = v; }
  pc = 0x12034168; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203fd30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203fd30); }
 let mut pc: u32 = 0x1203fd30;
 loop { match pc {
 0x1203fd30 => {
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_12007180(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203fd38(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203fd38); }
 let mut pc: u32 = 0x1203fd38;
 loop { match pc {
 0x12034168 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1203418e); f_12035d22(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203fd38 => {
  { let v: u32 = 0x120424b8u32; cpu.eax = v; }
  pc = 0x12034168; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203fd50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203fd50); }
 let mut pc: u32 = 0x1203fd50;
 loop { match pc {
 0x1203fd50 => {
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_12007180(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203fd58(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203fd58); }
 let mut pc: u32 = 0x1203fd58;
 loop { match pc {
 0x12034168 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1203418e); f_12035d22(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203fd58 => {
  { let v: u32 = 0x120424e0u32; cpu.eax = v; }
  pc = 0x12034168; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203fd70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203fd70); }
 let mut pc: u32 = 0x1203fd70;
 loop { match pc {
 0x1203fd70 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203fd79); f_1202dba0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
